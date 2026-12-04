use super::*;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub(super) struct Info {
    pub keys: Option<usize>,
    pub bytes: Option<u64>,
    pub error: Option<String>,
}
struct Slot {
    version: u64,
    source_revision: u64,
    info: Option<Info>,
}
type Pending = (PathBuf, u64, mpsc::Receiver<Info>);
#[derive(Default)]
pub(super) struct Inspector {
    entries: HashMap<PathBuf, Slot>,
    queue: VecDeque<PathBuf>,
    pending: Option<Pending>,
    version: u64,
    source_revision: u64,
}
impl Inspector {
    pub fn request(&mut self, path: &Path) -> Option<&Info> {
        if !self.entries.contains_key(path) {
            self.enqueue(path.to_owned());
        }
        self.entries.get(path).and_then(|slot| slot.info.as_ref())
    }
    fn enqueue(&mut self, path: PathBuf) {
        self.version = self.version.wrapping_add(1);
        self.entries.insert(
            path.clone(),
            Slot {
                version: self.version,
                source_revision: self.source_revision,
                info: None,
            },
        );
        self.queue.push_back(path);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.queue.clear();
        // Keep draining the one in-flight reader before starting another one.
    }
    pub fn committed(&mut self, file: &FileReport, revision: u64) {
        if file.error.is_some() {
            return;
        }
        let in_place = file.output.as_ref() == Some(&file.source);
        let info = Info {
            keys: if in_place {
                file.after_keys
            } else {
                file.before_keys
            },
            bytes: if in_place {
                file.after_bytes
            } else {
                file.before_bytes
            },
            error: None,
        };
        self.version = self.version.wrapping_add(1);
        self.entries.insert(
            file.source.clone(),
            Slot {
                version: self.version,
                source_revision: revision,
                info: Some(info),
            },
        );
    }
    pub fn poll(&mut self, ctx: &egui::Context, batch_running: bool) {
        let (generation, changes) =
            crate::animation_workspace::revisions::changed_since(ctx, self.source_revision);
        self.source_revision = generation;
        for (path, version) in changes {
            if self
                .entries
                .get(&path)
                .is_some_and(|slot| slot.source_revision < version)
            {
                self.enqueue(path);
            }
        }
        if let Some((path, version, rx)) = &self.pending {
            let result = match rx.try_recv() {
                Ok(info) => Some(info),
                Err(mpsc::TryRecvError::Disconnected) => Some(Info {
                    keys: None,
                    bytes: None,
                    error: Some("File info reader disconnected".into()),
                }),
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(info) = result {
                if let Some(slot) = self.entries.get_mut(path)
                    && slot.version == *version
                {
                    slot.info = Some(info);
                }
                self.pending = None;
            }
        }
        if self.pending.is_none() && !batch_running {
            while let Some(path) = self.queue.pop_front() {
                let Some(slot) = self.entries.get(&path).filter(|slot| slot.info.is_none()) else {
                    continue;
                };
                let version = slot.version;
                let target = path.clone();
                let (tx, rx) = mpsc::channel();
                self.pending = Some((path, version, rx));
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let info =
                        std::panic::catch_unwind(|| read(&target)).unwrap_or_else(|_| Info {
                            keys: None,
                            bytes: None,
                            error: Some("File info reader panicked".into()),
                        });
                    let _ = tx.send(info);
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                    ctx.request_repaint_of(egui::ViewportId(window_id()));
                });
                break;
            }
        }
        if self.pending.is_some() || !self.queue.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

fn read(path: &Path) -> Info {
    let mut info = Info {
        keys: None,
        bytes: None,
        error: None,
    };
    let result = (|| -> Result<usize, String> {
        let bytes = fs::metadata(path).map_err(|e| e.to_string())?.len();
        info.bytes = Some(bytes);
        if bytes > 64 * 1024 * 1024 {
            return Err("Input exceeds 64 MiB processing budget".into());
        }
        let source = fs::read(path).map_err(|e| e.to_string())?;
        info.bytes = Some(source.len() as u64);
        if source.len() > 64 * 1024 * 1024 {
            return Err("Input exceeds 64 MiB processing budget".into());
        }
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("anim"))
        {
            let text = std::str::from_utf8(&source).map_err(|e| e.to_string())?;
            let docs = parse_unity_yaml(text);
            let clips: Vec<_> = docs
                .iter()
                .filter(|doc| doc.type_name == "AnimationClip")
                .collect();
            if clips.is_empty() {
                return Err("No AnimationClip in YAML".into());
            }
            Ok(clips
                .iter()
                .map(|doc| animation_curves::keyframe_count(&doc.text))
                .sum())
        } else {
            // Counting needs no retained DOM or sampled timeline.
            let scene = ufbx::load_memory(&source, fbx_preview_options())
                .map_err(|e| format!("FBX import failed: {e:?}"))?;
            Ok(scene
                .anim_curves
                .iter()
                .map(|curve| curve.keyframes.len())
                .sum())
        }
    })();
    match result {
        Ok(keys) => info.keys = Some(keys),
        Err(error) => info.error = Some(error),
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_match_serialized_report_and_stale_reader_cannot_replace_committed_stats() {
        let temp = super::super::tests::Temp::new();
        let path = temp.0.join("two.anim");
        let source = format!(
            "{}{}",
            super::super::tests::clip(74),
            super::super::tests::clip(75)
        );
        fs::write(&path, &source).unwrap();
        let before = read(&path);
        assert_eq!(before.keys, Some(6));
        assert_eq!(before.bytes, Some(source.len() as u64));
        let report = run(vec![path.clone()], temp.0.join("report"), false, 0.001).unwrap();
        let row = &report.files[0];
        let mut cache = Inspector::default();
        let target = row.source.clone();
        cache.request(&target);
        let old_version = cache.entries[&target].version;
        let (tx, rx) = mpsc::channel();
        cache.pending = Some((target.clone(), old_version, rx));
        cache.committed(row, 0);
        tx.send(before).unwrap();
        cache.poll(&egui::Context::default(), false);
        let info = cache.request(&target).unwrap();
        assert_eq!(info.keys, row.after_keys);
        assert_eq!(info.bytes, row.after_bytes);
        let actual = read(&path);
        assert_eq!(actual.keys, row.after_keys);
        assert_eq!(actual.bytes, row.after_bytes);
        let bad = temp.0.join("bad.fbx");
        fs::write(&bad, "bad").unwrap();
        let failed = read(&bad);
        assert_eq!(failed.bytes, Some(3));
        assert!(failed.keys.is_none() && failed.error.is_some());
    }
}
