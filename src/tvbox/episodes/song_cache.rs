use super::{Player, projected_lines, raw_lines};
use crate::{
    background_tasks::{Outcome, Progress, Target, Task},
    localization::tr,
    network_video::Source,
    tvbox::{parser, playback_source},
};
use eframe::egui;
use std::sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};

const SONG_WORKERS: usize = 8;

fn cancellation_channels(total: usize) -> (Vec<mpsc::Sender<()>>, Vec<mpsc::Receiver<()>>) {
    (0..total.min(SONG_WORKERS))
        .map(|_| mpsc::channel())
        .unzip()
}

// The site resolver may hold shared script state. Serialize it, but release the
// queue before probing, downloading and writing lyrics.
fn run_songs<T: Send>(
    order: impl Iterator<Item = usize> + Send,
    receivers: Vec<mpsc::Receiver<()>>,
    limit: &AtomicUsize,
    stop: &AtomicBool,
    resolve: impl FnMut(usize) -> Result<T, String> + Send,
    download: impl Fn(T, &mpsc::Receiver<()>) -> Result<(), String> + Sync,
    update: impl Fn(usize, Option<Result<(), String>>) + Sync,
) {
    let queue = Mutex::new((order.peekable(), resolve, 0usize));
    let available = std::sync::Condvar::new();
    std::thread::scope(|scope| {
        for rx in receivers {
            let (queue, download, update) = (&queue, &download, &update);
            let available = &available;
            scope.spawn(move || {
                loop {
                    let (index, item) = {
                        let mut q = queue.lock().unwrap();
                        while q.2 >= limit.load(Ordering::Relaxed).clamp(1, SONG_WORKERS)
                            && !stop.load(Ordering::Relaxed)
                            && q.0.peek().is_some()
                        {
                            q = available
                                .wait_timeout(q, std::time::Duration::from_millis(200))
                                .unwrap()
                                .0;
                        }
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        let Some(index) = q.0.next() else { break };
                        q.2 += 1;
                        update(index, None);
                        (index, (q.1)(index))
                    };
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let mut result = item.and_then(|item| download(item, &rx));
                    for attempt in 1..=2 {
                        if result.is_ok() || stop.load(Ordering::Relaxed) {
                            break;
                        }
                        if !matches!(
                            rx.recv_timeout(std::time::Duration::from_millis(400 * attempt)),
                            Err(mpsc::RecvTimeoutError::Timeout)
                        ) {
                            break;
                        }
                        let item = {
                            let mut q = queue.lock().unwrap();
                            if stop.load(Ordering::Relaxed) {
                                break;
                            }
                            (q.1)(index)
                        };
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        result = item.and_then(|item| download(item, &rx));
                    }
                    update(index, Some(result));
                    queue.lock().unwrap().2 -= 1;
                    available.notify_all();
                }
            });
        }
    });
}

fn song_path(folder: &std::path::Path, index: usize, name: &str) -> std::path::PathBuf {
    let safe = crate::video_extract::filename(name);
    let budget = 244usize.saturating_sub(folder.to_string_lossy().encode_utf16().count() + 9);
    let mut title = String::new();
    for ch in safe.chars() {
        if title.encode_utf16().count() + ch.len_utf16() > budget {
            break;
        }
        title.push(ch);
    }
    folder.join(format!("{:03} - {title}.track", index + 1))
}

fn song_exists(base: &std::path::Path) -> bool {
    ["flac", "mp3", "m4a", "ogg", "wav", "mka"]
        .iter()
        .any(|ext| base.with_extension(ext).is_file())
}

impl Player {
    pub(crate) fn current_song_path(&self) -> std::path::PathBuf {
        let name = projected_lines(&self.movie)
            .into_iter()
            .nth(self.line)
            .and_then(|(_, _, songs)| songs.into_iter().nth(self.episode))
            .map(|(name, _)| name)
            .unwrap_or_default();
        song_path(&self.song_folder(), self.episode, &name)
    }
    pub(crate) fn song_folder(&self) -> std::path::PathBuf {
        use sha2::{Digest, Sha256};
        let key = format!(
            "{:x}",
            Sha256::digest(format!("{}:{}", self.key, self.line))
        );
        let title: String = crate::video_extract::filename(&self.movie.vod_name)
            .chars()
            .take(40)
            .collect();
        crate::app_cache::network_root()
            .join("playlists")
            .join(format!("{title} [{}]", &key[..10]))
    }
    pub(crate) fn has_song_list(&mut self) -> bool {
        if let Some((line, multiple)) = self.song_line {
            if line == self.line {
                return multiple;
            }
        }
        let multiple = projected_lines(&self.movie)
            .get(self.line)
            .is_some_and(|(_, _, songs)| songs.len() > 1);
        self.song_line = Some((self.line, multiple));
        multiple
    }

    fn song_list_key(&self) -> egui::Id {
        egui::Id::unique(("song-cache", &self.project, &self.key, self.line))
    }

    pub(crate) fn song_list_running(&self, ctx: &egui::Context) -> bool {
        ctx.data(|data| data.get_temp::<Weak<()>>(self.song_list_key()))
            .and_then(|weak| weak.upgrade())
            .is_some()
    }

    // Keep the worker independent of the currently selected song and player lifetime.
    pub(crate) fn song_list_button(&self, ui: &mut egui::Ui, source: &Source, busy: bool) {
        let key = self.song_list_key();
        let retry_key = key.with("failed_songs");
        let ctx = ui.ctx().clone();
        let failed = ctx.data(|d| d.get_temp::<Arc<Vec<usize>>>(retry_key));
        let all = ui
            .add_enabled(!busy, egui::Button::new(tr("缓存整个歌单")))
            .clicked();
        let retry = failed.is_some()
            && ui
                .add_enabled(!busy, egui::Button::new(tr("重试")))
                .clicked();
        if !all && !retry {
            return;
        }
        let Some((origin, flag, songs)) = projected_lines(&self.movie).into_iter().nth(self.line)
        else {
            return;
        };
        let flag = raw_lines(&self.movie)
            .into_iter()
            .nth(origin)
            .map(|v| v.0)
            .unwrap_or(flag);
        let lifetime = Arc::new(());
        ui.ctx()
            .data_mut(|data| data.insert_temp(key, Arc::downgrade(&lifetime)));
        let movie = self.movie.clone();
        let site = self.site.clone();
        let initialize = self.initialize_on_play;
        let active = self.episode;
        let current = (source.selection(), source.lyrics.clone());
        let order: Vec<_> = song_order(songs.len(), active)
            .filter(|i| {
                !retry
                    || failed
                        .as_ref()
                        .is_some_and(|indices| indices.binary_search(i).is_ok())
            })
            .collect();
        ctx.data_mut(|d| d.remove::<Arc<Vec<usize>>>(retry_key));
        let total = order.len();
        if total == 0 {
            return;
        }
        let progress = Arc::new(Mutex::new((
            0usize,
            std::collections::BTreeMap::<usize, String>::new(),
        )));
        let status = progress.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let stopping = stop.clone();
        let (senders, receivers) = cancellation_channels(total);
        let threads = self.batch_threads.clone();
        let folder = self.song_folder();
        let task = Task::start(
            ui.ctx(),
            "歌单缓存",
            movie.vod_name.clone(),
            move || {
                let (done, names) = status.lock().unwrap().clone();
                let name = names.into_values().collect::<Vec<_>>().join(" · ");
                Progress {
                    stage: format!("{done}/{total} · {name}"),
                    fraction: Some(done as f32 / total as f32),
                    cancellable: !stopping.load(Ordering::Relaxed),
                }
            },
            Some(Box::new(move || {
                cancel.store(true, Ordering::Relaxed);
                for tx in &senders {
                    let _ = tx.send(());
                }
            })),
        );
        std::thread::spawn(move || {
            let failures = Mutex::new(std::collections::BTreeMap::new());
            let paths: Vec<_> = songs
                .iter()
                .enumerate()
                .map(|(i, (name, _))| song_path(&folder, i, name))
                .collect();
            let saved = Mutex::new(std::collections::HashMap::new());
            let mut tried_current = false;
            let mut needs_init = initialize;
            run_songs(
                order.into_iter(),
                receivers,
                &threads,
                &stop,
                |index| {
                    let (name, id) = &songs[index];
                    if song_exists(&paths[index]) {
                        saved.lock().unwrap().entry(index).or_insert(true);
                        if paths[index].with_extension("lrc").is_file() {
                            return Ok((index, None));
                        }
                    }
                    if index == active && !tried_current {
                        tried_current = true;
                        Ok((index, Some(current.clone())))
                    } else {
                        if needs_init {
                            site.initialize(25)?;
                            needs_init = false;
                        }
                        if stop.load(Ordering::Relaxed) {
                            return Err(tr("任务已取消").into());
                        }
                        let mut body = serde_json::json!({"flag":flag,"id":id,"vipFlags":[]});
                        let value = site.request("play", &body, 25)?;
                        body["_utvbox_movie"] = parser::movie_context(&movie, &songs, id);
                        let resolved = parser::resolve(&site, &body, value, &stop)?;
                        let song =
                            playback_source(&resolved, format!("{} · {name}", movie.vod_name))?;
                        Ok((index, Some((song.selection(), song.lyrics))))
                    }
                },
                |(index, item), rx| {
                    let base = &paths[index];
                    if song_exists(base) {
                        saved.lock().unwrap().entry(index).or_insert(true);
                        if let Some((_, Some(lyrics))) = item
                            && !lyrics.trim().is_empty()
                            && !base.with_extension("lrc").is_file()
                        {
                            return crate::remote_file::save_song_lyrics(base, &lyrics);
                        }
                        return Ok(());
                    }
                    let (selection, lyrics) =
                        item.ok_or_else(|| tr("缓存结果不完整。").to_owned())?;
                    let reused = selection.fully_cached() || selection.downloaded().is_some();
                    let result = crate::remote_file::cache_song(selection.clone(), lyrics, rx);
                    if selection.fully_cached() || selection.downloaded().is_some() {
                        crate::remote_file::collect_song(base, &selection)?;
                        saved.lock().unwrap().entry(index).or_insert(reused);
                    }
                    result
                },
                |index, result| {
                    let name = &songs[index].0;
                    let mut state = progress.lock().unwrap();
                    if let Some(result) = result {
                        state.0 += 1;
                        state.1.remove(&index);
                        if let Err(error) = result
                            && !stop.load(Ordering::Relaxed)
                        {
                            failures
                                .lock()
                                .unwrap()
                                .insert(index, format!("{name} · {error}"));
                        }
                    } else {
                        state.1.insert(index, name.clone());
                    }
                },
            );
            let saved = saved.into_inner().unwrap();
            let failures = failures.into_inner().unwrap();
            let lyrics = failures.keys().filter(|i| saved.contains_key(*i)).count();
            let failed = failures.len() - lyrics;
            let reused = saved.values().filter(|v| **v).count();
            if !failures.is_empty() {
                ctx.data_mut(|data| {
                    data.insert_temp(
                        retry_key,
                        Arc::new(failures.keys().copied().collect::<Vec<_>>()),
                    )
                });
            }
            let failures = failures.into_values().collect::<Vec<_>>();
            drop(lifetime);
            let cancelled = stop.load(Ordering::Relaxed);
            let mut status = format!(
                "{} {} · {} {} · {} {}",
                tr("新下载"),
                saved.len() - reused,
                tr("复用"),
                reused,
                tr("失败"),
                failed
            );
            if lyrics > 0 {
                status.push_str(&format!(" · {} {lyrics}", tr("歌词失败")));
            }
            if cancelled {
                status.push_str(&format!(
                    " · {} {}",
                    tr("未完成"),
                    total - saved.len() - failed
                ));
            }
            task.finish(Outcome::Batch {
                target: Target::File(folder),
                status,
                error: failures.join("\n"),
                cancelled,
            });
        });
    }
}

fn song_order(total: usize, active: usize) -> impl Iterator<Item = usize> {
    (active < total)
        .then_some(active)
        .into_iter()
        .chain((0..total).filter(move |&i| i != active))
}

#[test]
fn parallel_songs_cancel_all_active_downloads() {
    let (senders, receivers) = cancellation_channels(12);
    let (started, events) = mpsc::channel();
    let acknowledged = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            run_songs(
                song_order(12, 7),
                receivers,
                &AtomicUsize::new(3),
                &stop,
                Ok,
                |i, rx| {
                    started.send(i).unwrap();
                    rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
                    acknowledged.fetch_add(1, Ordering::Relaxed);
                    Ok(())
                },
                |_, _| {},
            );
        });
        let mut active: Vec<_> = (0..3)
            .map(|_| {
                events
                    .recv_timeout(std::time::Duration::from_secs(3))
                    .unwrap()
            })
            .collect();
        stop.store(true, Ordering::Relaxed);
        for tx in senders {
            // Idle workers may already have observed the stop flag and exited.
            let _ = tx.send(());
        }
        active.sort_unstable();
        assert_eq!(active, [0, 1, 7]);
    });
    assert_eq!(acknowledged.load(Ordering::Relaxed), 3);
    assert!(events.try_recv().is_err());
}

#[test]
fn playlist_counts_each_result_once_after_failures() {
    let (_senders, receivers) = cancellation_channels(9);
    let results = Mutex::new(Vec::new());
    let attempts = AtomicUsize::new(0);
    run_songs(
        0..9,
        receivers,
        &AtomicUsize::new(4),
        &AtomicBool::new(false),
        |i| if i == 1 { Err("resolve".into()) } else { Ok(i) },
        |i, _| {
            if i == 4 {
                attempts.fetch_add(1, Ordering::Relaxed);
                Err("download".into())
            } else {
                Ok(())
            }
        },
        |i, r| {
            if let Some(result) = r {
                results.lock().unwrap().push((i, result.is_ok()))
            }
        },
    );
    assert_eq!(attempts.load(Ordering::Relaxed), 3);
    let mut results = results.into_inner().unwrap();
    results.sort_unstable();
    assert_eq!(
        results,
        (0..9).map(|i| (i, i != 1 && i != 4)).collect::<Vec<_>>()
    );
}

#[test]
fn resume_skips_completed_track_and_retries_interrupted_track() {
    let folder = std::env::temp_dir().join(format!(
        "uyv-resume-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let paths = [song_path(&folder, 0, "同名"), song_path(&folder, 1, "同名")];
    std::fs::write(paths[0].with_extension("flac"), b"saved").unwrap();
    std::fs::write(paths[1].with_extension("part"), b"partial").unwrap();
    let (_tx, rx) = cancellation_channels(2);
    let attempts = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    run_songs(
        0..2,
        rx,
        &AtomicUsize::new(2),
        &AtomicBool::new(false),
        Ok,
        |i, _| {
            if song_exists(&paths[i]) {
                return Ok(());
            }
            assert_eq!(i, 1);
            if attempts.fetch_add(1, Ordering::Relaxed) == 0 {
                return Err("temporary".into());
            }
            std::fs::write(paths[i].with_extension("flac"), b"complete").unwrap();
            Ok(())
        },
        |_, result| {
            if let Some(r) = result {
                r.unwrap();
                done.fetch_add(1, Ordering::Relaxed);
            }
        },
    );
    assert_eq!(done.load(Ordering::Relaxed), 2);
    assert_eq!(attempts.load(Ordering::Relaxed), 2);
    assert_eq!(
        std::fs::read(paths[0].with_extension("flac")).unwrap(),
        b"saved"
    );
    assert!(song_exists(&paths[1]));
    std::fs::remove_file(paths[1].with_extension("part")).unwrap();
    for path in paths {
        std::fs::remove_file(path.with_extension("flac")).unwrap();
    }
    std::fs::remove_dir(folder).unwrap();
}

#[test]
fn playlist_visits_all_pages_once() {
    let mut order: Vec<_> = song_order(360, 45).collect();
    assert_eq!(order[0], 45);
    order.sort_unstable();
    assert_eq!(order, (0..360).collect::<Vec<_>>());
}
