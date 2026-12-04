//! Bounded read-ahead: reading continues while presentation waits for data.
use super::*;
use std::sync::atomic::AtomicUsize;

#[derive(Default)]
pub(super) struct Recovery { until:Option<Instant>, last:Option<Instant>, level:u8 }
impl Recovery {
    pub fn start(&mut self,now:Instant,startup:bool){
        self.level=if startup||self.last.is_none_or(|last|now.saturating_duration_since(last)>Duration::from_secs(30)){0}else{(self.level+1).min(2)};
        self.last=Some(now);
        self.until=Some(now+Duration::from_millis(if startup{1500}else{[3000,5000,8000][self.level as usize]}));
    }
    pub fn ready(&self,now:Instant)->bool{self.until.is_none_or(|until|now>=until)}
}

// Probe the actual installed binary: newer FFmpeg versions may remove this
// input option. Keep the packet queue bounded and skip unsupported versions.
pub(super) fn packet_prefetch_supported(ffmpeg:&Path)->bool {
    static CACHE:std::sync::OnceLock<Mutex<std::collections::HashMap<PathBuf,bool>>>=std::sync::OnceLock::new();
    let cache=CACHE.get_or_init(Default::default);
    if let Some(value)=cache.lock().unwrap().get(ffmpeg).copied(){return value;}
    let supported=command(ffmpeg).args(["-v","error","-thread_queue_size","512","-f","lavfi","-i","anullsrc","-t","0","-f","null","-"]).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|status|status.success());
    cache.lock().unwrap().insert(ffmpeg.to_owned(),supported);supported
}

#[derive(Default)]
pub(super) struct QueueState {
    pub queued: AtomicUsize,
    pub ended: AtomicBool,
    pub target: AtomicUsize,
}
pub(super) struct ReadAhead {
    receiver: mpsc::Receiver<Result<Vec<u8>, String>>,
    pub state: Arc<QueueState>,
}
pub(super) enum Chunk {
    Data(Vec<u8>),
    Pending,
    End,
}
impl ReadAhead {
    pub fn start(
        mut reader: impl Read + Send + 'static,
        block: usize,
        capacity: usize,
        state: Arc<QueueState>,
        control: Arc<Control>,
    ) -> Self {
        let (sender, receiver) = mpsc::sync_channel(capacity);
        state.target.store(capacity, Ordering::Relaxed);
        let progress = state.clone();
        std::thread::spawn(move || {
            while !control.stop.load(Ordering::Relaxed) {
                let mut bytes = vec![0; block];
                let mut count = 0;
                let mut failure = None;
                while count < block && !control.stop.load(Ordering::Relaxed) {
                    match reader.read(&mut bytes[count..]) {
                        Ok(0) => break,
                        Ok(n) => count += n,
                        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(error) => {
                            failure = Some(error.to_string());
                            break;
                        }
                    }
                }
                if count == 0 && failure.is_none() {
                    break;
                }
                bytes.truncate(count);
                let failed = failure.is_some();
                let mut message = failure.map_or_else(|| Ok(bytes), Err);
                progress.queued.fetch_add(1, Ordering::Relaxed);
                loop {
                    if control.stop.load(Ordering::Relaxed) {
                        progress.queued.fetch_sub(1, Ordering::Relaxed);
                        progress.ended.store(true, Ordering::Release);
                        return;
                    }
                    match sender.try_send(message) {
                        Ok(()) => break,
                        Err(mpsc::TrySendError::Full(value)) => {
                            message = value;
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        Err(mpsc::TrySendError::Disconnected(_)) => {
                            progress.queued.fetch_sub(1, Ordering::Relaxed);
                            progress.ended.store(true, Ordering::Release);
                            return;
                        }
                    }
                }
                if failed || count < block {
                    break;
                }
            }
            progress.ended.store(true, Ordering::Release);
        });
        Self { receiver, state }
    }
    pub fn next(&self) -> Result<Chunk, String> {
        match self.receiver.try_recv() {
            Ok(value) => {
                self.state.queued.fetch_sub(1, Ordering::Relaxed);
                value.map(Chunk::Data)
            }
            Err(mpsc::TryRecvError::Empty) => Ok(Chunk::Pending),
            Err(mpsc::TryRecvError::Disconnected) => Ok(Chunk::End),
        }
    }
}

pub(super) fn video_capacity(bytes_per_frame: usize, fps: f64) -> usize {
    // At most 64 MiB queued, two seconds, or 120 frames. Two extra in-flight
    // frames (reader/presenter) are outside this queue budget.
    let memory = (64 * 1024 * 1024 / bytes_per_frame.max(1)).max(1);
    let time = (fps * 2.0).ceil().clamp(1.0, 120.0) as usize;
    memory.min(time)
}
pub(super) fn ready(queued: usize, target: usize, ended: bool) -> bool {
    ended || (target > 0 && queued >= target)
}

#[derive(Default)]
pub(super) struct Notice {
    waiting_since: Option<Instant>,
    waits: std::collections::VecDeque<Instant>,
    last_notice: Option<Instant>,
    visible_until: Option<Instant>,
}
impl Notice {
    pub fn update(&mut self, now: Instant, buffering: bool, paused: bool) -> bool {
        if paused {
            self.waiting_since = None;
            self.waits.clear();
            self.visible_until = None;
            return false;
        }
        while self
            .waits
            .front()
            .is_some_and(|time| now.saturating_duration_since(*time) >= Duration::from_secs(30))
        {
            self.waits.pop_front();
        }
        if buffering {
            if self.waiting_since.is_none() {
                self.waiting_since = Some(now);
                self.waits.push_back(now);
            }
        } else {
            self.waiting_since = None;
        }
        let slow = self
            .waiting_since
            .is_some_and(|time| now.saturating_duration_since(time) >= Duration::from_secs(8))
            || self.waits.len() >= 3;
        if slow
            && self
                .last_notice
                .is_none_or(|time| now.saturating_duration_since(time) >= Duration::from_secs(30))
        {
            self.last_notice = Some(now);
            self.visible_until = Some(now + Duration::from_secs(5));
        }
        self.visible_until.is_some_and(|time| now < time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_underruns_wait_longer_and_stable_playback_resets_them(){
        let now=Instant::now();let mut recovery=Recovery::default();
        for (offset,seconds) in [(0,3),(10,5),(20,8),(30,8),(70,3)] {
            let start=now+Duration::from_secs(offset);recovery.start(start,false);
            assert!(!recovery.ready(start+Duration::from_secs(seconds)-Duration::from_millis(1)));
            assert!(recovery.ready(start+Duration::from_secs(seconds)));
        }
    }
    #[test]
    fn recovery_requires_a_reserve_but_short_final_tails_can_drain() {
        assert!(!ready(2, 20, false));
        assert!(ready(20, 20, false));
        assert!(ready(2, 20, true));
        assert!(!ready(0, 0, false));
    }
    #[test]
    fn manual_pause_and_bursty_downloads_do_not_trigger_slow_source_notice() {
        let now = Instant::now();
        let mut notice = Notice::default();
        assert!(!notice.update(now, false, false));
        assert!(!notice.update(now + Duration::from_secs(60), false, false));
        assert!(!notice.update(now + Duration::from_secs(61), true, false));
        assert!(!notice.update(now + Duration::from_secs(100), true, true));
        assert!(!notice.update(now + Duration::from_secs(101), true, false));
        assert!(notice.update(now + Duration::from_secs(109), true, false));
        assert!(!notice.update(now + Duration::from_secs(115), true, false));
        assert!(notice.update(now + Duration::from_secs(140), true, false));
    }
    #[test]
    fn decoded_video_queue_respects_memory_and_time_limits() {
        for (bytes, fps) in [
            (1920 * 1080 * 4, 30.0),
            (3840 * 2160 * 3 / 2, 60.0),
            (640 * 360 * 3 / 2, 24.0),
        ] {
            let capacity = video_capacity(bytes, fps);
            assert!(capacity * bytes <= 64 * 1024 * 1024);
            assert!(capacity as f64 <= fps * 2.0);
        }
    }
    #[test]
    fn filling_a_buffer_never_cancels_a_manual_pause_or_advances_the_clock() {
        let mut control = frame_control();
        Arc::get_mut(&mut control).unwrap().network_buffer = true;
        let now = Instant::now();
        *control.clock.lock().unwrap() = Some(now - Duration::from_secs(10));
        control.suspend(None, Some(true));
        *control.pause_at.lock().unwrap() = Some(now - Duration::from_secs(3));
        control.suspend(Some(true), None);
        let frozen = control.elapsed();
        assert!((frozen - 7.0).abs() < 0.01);
        control.recovery.lock().unwrap().until=Some(Instant::now());
        control.refill();
        assert!(!control.buffering.load(Ordering::Relaxed));
        assert!(control.paused.load(Ordering::Relaxed));
        assert!((control.elapsed() - frozen).abs() < 0.001);
        control.suspend(Some(false), None);
        assert!(!control.suspended());
        assert!((control.elapsed() - frozen).abs() < 0.05);
    }
    #[test]
    fn audio_and_video_must_both_refill_and_video_wait_cannot_block_refilling() {
        let mut control = frame_control();
        let setup = Arc::get_mut(&mut control).unwrap();
        setup.network_buffer = true;
        setup.network_video = true;
        setup.audio_samples = Some(Arc::new(std::sync::atomic::AtomicU64::new(96000)));
        setup.video_queue.target.store(3, Ordering::Relaxed);
        control.suspend(None, Some(true));
        // The audio clock is ahead of video; refill must still be allowed.
        assert!(!control.wait_for_video());
        control.video_queue.queued.store(3, Ordering::Relaxed);
        control.refill();
        assert!(control.buffering.load(Ordering::Relaxed));
        control
            .audio_written
            .store(96000 + 288000, Ordering::Relaxed);
        control.recovery.lock().unwrap().until=Some(Instant::now());
        control.refill();
        assert!(!control.buffering.load(Ordering::Relaxed));
    }
    #[test]
    fn bounded_reader_keeps_tail_data_and_finishes_without_a_full_reserve() {
        let control = frame_control();
        let state = Arc::new(QueueState::default());
        let reader = ReadAhead::start(
            std::io::Cursor::new(vec![1, 2, 3, 4, 5]),
            2,
            2,
            state,
            control.clone(),
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut result = Vec::new();
        loop {
            assert!(Instant::now() < deadline);
            match reader.next().unwrap() {
                Chunk::Data(bytes) => result.extend(bytes),
                Chunk::End => break,
                Chunk::Pending => std::thread::yield_now(),
            }
        }
        assert_eq!(result, [1, 2, 3, 4, 5]);
        assert!(reader.state.ended.load(Ordering::Acquire));
        assert_eq!(reader.state.queued.load(Ordering::Relaxed), 0);
    }
}
