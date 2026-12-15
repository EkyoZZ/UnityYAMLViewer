use super::narration::Options;
use crate::{
    localization::tr,
    speech_component::{self, Engine, Worker},
};
use eframe::egui;
use rodio::{OutputStream, Sink, Source, buffer::SamplesBuffer};
use std::{
    io::{BufWriter, Read, Write},
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, RecvTimeoutError, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Waiting {
    Loading,
    Synthesizing,
    Buffering,
}

pub(super) enum Event {
    Waiting(Waiting),
    Playing(usize),
    Finished,
    Error(String),
}

pub(super) struct Player {
    // Dropping the only sender wakes the playback thread even during inference.
    pause: mpsc::Sender<bool>,
    events: mpsc::Receiver<Event>,
}

pub(super) struct Utterance {
    pub paragraph: usize,
    pub text: String,
}

impl Player {
    pub(super) fn start(sentences: Vec<Utterance>, options: Options, ctx: egui::Context) -> Self {
        let (pause, controls) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let fallback = tx.clone();
        let spawn = thread::Builder::new()
            .name("reading-audio".into())
            .spawn(move || {
                let notify = |event| {
                    if tx.send(event).is_ok() {
                        ctx.request_repaint();
                    }
                };
                match play(sentences, options, controls, &notify) {
                    Ok(()) => notify(Event::Finished),
                    Err(error) => notify(Event::Error(tr(&error).to_owned())),
                }
            });
        if let Err(error) = spawn {
            let _ = fallback.send(Event::Error(start_failed(error)));
        }
        Self { pause, events }
    }

    pub(super) fn poll(&self) -> Option<Event> {
        self.events.try_recv().ok()
    }

    pub(super) fn set_paused(&self, paused: bool) {
        let _ = self.pause.send(paused);
    }

    #[cfg(test)]
    pub(super) fn simulated() -> (Self, mpsc::Sender<Event>, mpsc::Receiver<bool>) {
        let (pause, controls) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        (Self { pause, events }, tx, controls)
    }
}

fn start_failed(error: std::io::Error) -> String {
    format!("{}: {error}", tr("无法启动朗读进程"))
}

fn disconnected() -> String {
    tr("朗读进程通信中断").to_owned()
}

fn play(
    sentences: Vec<Utterance>,
    options: Options,
    controls: mpsc::Receiver<bool>,
    notify: &impl Fn(Event),
) -> Result<(), String> {
    let total = sentences.len();
    if total == 0 {
        return Ok(());
    }
    let qwen = options.engine == Engine::Qwen3;
    if qwen {
        notify(Event::Waiting(Waiting::Loading));
    }
    let mut lease = qwen
        .then(|| speech_component::acquire_model(true))
        .transpose()?;
    let warm = lease.as_mut().and_then(|lease| lease.take_qwen());
    let mut command = match options.engine {
        Engine::Kokoro => crate::kokoro::worker_command()?,
        Engine::Qwen3 => crate::qwen_tts::worker_command()?,
    };
    let (_stream, output) =
        OutputStream::try_default().map_err(|e| format!("{}: {e}", tr("无法打开音频输出设备")))?;
    let sink =
        Sink::try_new(&output).map_err(|e| format!("{}: {e}", tr("无法打开音频输出设备")))?;
    match controls.try_recv() {
        Err(TryRecvError::Disconnected) => return Ok(()),
        Ok(true) => sink.pause(),
        _ => {}
    }
    let mut worker = if let Some(reused) = warm {
        notify(Event::Waiting(Waiting::Synthesizing));
        reused
    } else {
        Worker(
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(start_failed)?,
        )
    };
    let mut input = BufWriter::new(worker.0.stdin.take().ok_or_else(disconnected)?);
    let mut output = worker.0.stdout.take().ok_or_else(disconnected)?;
    // Backpressure limits the queued audio even if paused mid-sentence.
    let (send, audio) = mpsc::sync_channel(0);
    let synthesis = thread::Builder::new()
        .name("reading-synthesis".into())
        .spawn(move || {
            let mut previous_paragraph = None;
            for Utterance { paragraph, text } in sentences {
                let mut request = serde_json::json!({
                    "text": text, "sid": options.speaker(),
                    "speed": options.speed, "style": options.style()
                });
                if qwen {
                    // Never carry an unclosed quote into another paragraph or a reused worker.
                    request["continuation"] = (previous_paragraph == Some(paragraph)).into();
                    previous_paragraph = Some(paragraph);
                }
                if writeln!(input, "{request}")
                    .and_then(|_| input.flush())
                    .is_err()
                {
                    let _ = send.send(Err(disconnected()));
                    return None;
                }
                loop {
                    let response = read_frame(&mut output);
                    let done = matches!(&response, Ok(Frame::Audio { last: true, .. }));
                    let failed = response.is_err();
                    if send.send(response).is_err() || failed {
                        return None;
                    }
                    if done {
                        break;
                    }
                }
            }
            Some((input.into_inner().ok()?, output))
        })
        .map_err(start_failed)?;

    let playing = Arc::new(AtomicUsize::new(usize::MAX));
    let mut queued = 0;
    let mut failure = None;
    let mut empty_since = None;
    let mut buffering = false;
    let mut started = false;
    let capacity = if qwen { 5 } else { 2 };
    loop {
        match controls.recv_timeout(Duration::from_millis(10)) {
            Ok(true) => sink.pause(),
            Ok(false) => sink.play(),
            Err(RecvTimeoutError::Disconnected) => {
                sink.stop();
                return Ok(());
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        let index = playing.swap(usize::MAX, Ordering::Relaxed);
        if index != usize::MAX {
            started = true;
            empty_since = None;
            buffering = false;
            notify(Event::Playing(index));
        }
        if queued == total || failure.is_some() {
            if sink.empty() {
                if failure.is_none()
                    && let Some(lease) = lease.as_mut()
                    && let Ok(Some((input, output))) = synthesis.join()
                {
                    worker.0.stdin = Some(input);
                    worker.0.stdout = Some(output);
                    lease.park_qwen(worker);
                }
                return failure.map_or(Ok(()), Err);
            }
        } else if sink.len() < capacity {
            match audio.try_recv() {
                Ok(Ok(Frame::Ready)) => notify(Event::Waiting(Waiting::Synthesizing)),
                Ok(Ok(Frame::Audio { samples, last })) => {
                    sink.append(mark_start(samples, queued, playing.clone()));
                    queued += usize::from(last);
                }
                Ok(Err(error)) => failure = Some(error),
                Err(TryRecvError::Disconnected) => failure = Some(disconnected()),
                Err(TryRecvError::Empty) => {
                    if qwen
                        && started
                        && !buffering
                        && !sink.is_paused()
                        && sink.empty()
                        && empty_since.get_or_insert_with(Instant::now).elapsed()
                            >= Duration::from_millis(300)
                    {
                        buffering = true;
                        notify(Event::Waiting(Waiting::Buffering));
                    }
                }
            }
        }
    }
}

fn mark_start(
    samples: SamplesBuffer<i16>,
    index: usize,
    playing: Arc<AtomicUsize>,
) -> impl Source<Item = i16> {
    // Rodio calls this on the first sample consumed, after any pause or queue wait.
    // Keep channel sends and UI wakeups off the device's audio callback.
    let mut pending = true;
    samples.periodic_access(Duration::from_secs(1), move |_| {
        if std::mem::take(&mut pending) {
            playing.store(index, Ordering::Relaxed);
        }
    })
}

#[derive(Debug)]
enum Frame {
    Ready,
    Audio {
        samples: SamplesBuffer<i16>,
        last: bool,
    },
}

fn read_frame(reader: &mut impl Read) -> Result<Frame, String> {
    let invalid = || tr("朗读进程返回了无效音频").to_owned();
    let mut header = [0; 8];
    reader.read_exact(&mut header).map_err(|_| disconnected())?;
    let word = u32::from_le_bytes(header[..4].try_into().unwrap());
    let len = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
    if word == 1 && len == 0 {
        return Ok(Frame::Ready);
    }
    if word == 0 {
        if !(1..=4096).contains(&len) {
            return Err(invalid());
        }
        let mut message = vec![0; len];
        reader
            .read_exact(&mut message)
            .map_err(|_| disconnected())?;
        return Err(String::from_utf8(message).unwrap_or_else(|_| invalid()));
    }
    // High bit marks intermediate audio. Keep the original sentence index
    // until its last frame, including when the reader runs out of audio.
    let rate = word & 0x7fff_ffff;
    if !(8000..=192000).contains(&rate) || !(2..=16 * 1024 * 1024).contains(&len) || len % 2 != 0 {
        return Err(invalid());
    }
    let mut bytes = vec![0; len];
    reader.read_exact(&mut bytes).map_err(|_| disconnected())?;
    let samples: Vec<i16> = bytes
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    Ok(Frame::Audio {
        samples: SamplesBuffer::new(1, rate, samples),
        last: word == rate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn completed_worker_can_be_reused_once() {
        // A child of this test binary waits on stdin in place of any model.
        const CHILD: &str = "UYV_AUDIO_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let _ = std::io::stdin().read_exact(&mut [0; 1]);
            return;
        }
        let mut lease = speech_component::acquire_model(false).unwrap();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("completed_worker_can_be_reused_once")
            .env(CHILD, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let worker = Worker(child);
        let pid = worker.0.id();
        lease.park_qwen(worker);
        drop(lease);
        let mut lease = speech_component::acquire_model(true).unwrap();
        let mut worker = lease.take_qwen().unwrap();
        assert_eq!(worker.0.id(), pid);
        assert!(lease.take_qwen().is_none());
        assert!(worker.0.try_wait().unwrap().is_none());
    }

    #[test]
    fn pcm_is_little_endian_and_marked_only_when_played() {
        let mut bytes = &b"\xc0\x5d\0\0\x04\0\0\0\xfe\xff\x01\x02\0\0\0\0\x04\0\0\0oops"[..];
        let Frame::Audio {
            samples: audio,
            last: true,
        } = read_frame(&mut bytes).unwrap()
        else {
            panic!()
        };
        assert_eq!((audio.channels(), audio.sample_rate()), (1, 24000));
        let playing = Arc::new(AtomicUsize::new(usize::MAX));
        let mut source = mark_start(audio, 7, playing.clone());
        assert_eq!(playing.load(Ordering::Relaxed), usize::MAX);
        assert_eq!(source.next(), Some(-2));
        assert_eq!(playing.load(Ordering::Relaxed), 7);
        assert_eq!(source.next(), Some(513));
        assert_eq!(source.next(), None);
        assert_eq!(read_frame(&mut bytes).unwrap_err(), "oops");
        assert!(bytes.is_empty());
    }

    #[test]
    fn rejects_invalid_lengths_and_interrupted_audio() {
        for len in [0_u32, 1, 3, u32::MAX] {
            let header = [24000_u32.to_le_bytes(), len.to_le_bytes()].concat();
            assert_eq!(
                read_frame(&mut header.as_slice()).unwrap_err(),
                tr("朗读进程返回了无效音频")
            );
        }
        assert_eq!(
            read_frame(&mut &b"\xc0\x5d\0\0\x04\0\0\0\xff"[..]).unwrap_err(),
            disconnected()
        );
    }
    #[test]
    fn ready_and_streaming_chunks_only_advance_on_final_pcm() {
        let mut bytes = Vec::from(1u64.to_le_bytes());
        for word in [24000_u32 | 0x80000000, 24000, 48000] {
            bytes.extend(word.to_le_bytes());
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend(42_i16.to_le_bytes());
        }
        let mut bytes = bytes.as_slice();
        assert!(matches!(read_frame(&mut bytes), Ok(Frame::Ready)));
        let mut sentence = 0;
        for expected in [0, 0, 1] {
            let Frame::Audio { samples, last } = read_frame(&mut bytes).unwrap() else {
                panic!()
            };
            assert_eq!(sentence, expected);
            assert_eq!(
                samples.sample_rate(),
                if sentence == 0 { 24000 } else { 48000 }
            );
            sentence += usize::from(last);
        }
        assert_eq!(sentence, 2);
        assert!(bytes.is_empty());
    }
}
