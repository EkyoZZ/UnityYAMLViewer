use super::{atlas::MAX_SPRITES, natural_name_cmp, path_key};
use crate::localization::tr;
use eframe::egui;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

pub(super) struct Scan {
    result: mpsc::Receiver<Result<Vec<PathBuf>, String>>,
    cancelled: Arc<AtomicBool>,
}

impl Scan {
    pub(super) fn start(
        paths: Vec<PathBuf>,
        recursive: bool,
        existing: Vec<PathBuf>,
        ctx: &egui::Context,
    ) -> Self {
        let (sender, result) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = cancelled.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let images = collect(&paths, recursive, &existing, &stop);
            if sender.send(images).is_ok() {
                ctx.request_repaint();
            }
        });
        Self { result, cancelled }
    }

    pub(super) fn poll(&self) -> Option<Result<Vec<PathBuf>, String>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err(tr("图片处理任务中断，请重试。").into()))
            }
        }
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

fn collect(
    paths: &[PathBuf],
    recursive: bool,
    existing: &[PathBuf],
    cancelled: &AtomicBool,
) -> Result<Vec<PathBuf>, String> {
    let mut known: HashSet<_> = existing.iter().map(|p| path_key(p)).collect();
    let mut additions = Vec::new();
    let mut visited = HashSet::new();
    for path in paths {
        let start = additions.len();
        if path.is_file() {
            add(path, &mut known, existing.len(), &mut additions)?;
            continue;
        }
        let mut directories = vec![path.to_owned()];
        while let Some(dir) = directories.pop() {
            if cancelled.load(Ordering::Relaxed) {
                return Ok(Vec::new());
            }
            if !visited.insert(path_key(&dir)) {
                continue;
            }
            let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for entry in entries {
                if cancelled.load(Ordering::Relaxed) {
                    return Ok(Vec::new());
                }
                let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
                let path = entry.path();
                let kind = entry
                    .file_type()
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                if kind.is_dir() && recursive {
                    // Windows junctions can lead outside the directory or back to an ancestor.
                    #[cfg(windows)]
                    {
                        use std::os::windows::fs::MetadataExt;
                        if entry
                            .metadata()
                            .map_err(|e| format!("{}: {e}", path.display()))?
                            .file_attributes()
                            & 0x400
                            != 0
                        {
                            continue;
                        }
                    }
                    directories.push(path);
                } else if kind.is_file() {
                    add(&path, &mut known, existing.len(), &mut additions)?;
                }
            }
        }
        additions[start..].sort_by(|a, b| natural_name_cmp(a, b));
    }
    Ok(additions)
}

fn add(
    path: &Path,
    known: &mut HashSet<String>,
    existing: usize,
    additions: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if super::super::is_bitmap(path) && known.insert(path_key(path)) {
        if existing + additions.len() >= MAX_SPRITES {
            return Err(tr("单张图集最多支持 4096 张图片。").into());
        }
        additions.push(path.to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_import_includes_all_supported_names_and_only_recurses_when_selected() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("uyv-atlas-folder-{}-{nonce}", std::process::id()));
        fs::create_dir_all(root.join("tiles/nested")).unwrap();
        let files = [
            "source.png",
            "tile10.JPG",
            "tile2.webp",
            "tiles/tile2.webp",
            "tiles/nested/moss.tga",
            "notes.txt",
            "source.png.meta",
        ];
        for file in files {
            fs::write(root.join(file), []).unwrap();
        }
        let mut existing = vec![root.join("source.png")];
        let stop = AtomicBool::new(false);
        let direct = collect(std::slice::from_ref(&root), false, &existing, &stop).unwrap();
        assert_eq!(direct, [root.join("tile2.webp"), root.join("tile10.JPG")]);
        existing.extend(direct);
        let nested = collect(&[root.clone(), root.join("tiles")], true, &existing, &stop).unwrap();
        assert_eq!(
            nested,
            [
                root.join("tiles/nested/moss.tga"),
                root.join("tiles/tile2.webp")
            ]
        );
        existing.extend(nested);
        assert!(
            collect(std::slice::from_ref(&root), true, &existing, &stop)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            collect(
                &[root.join("tile10.JPG"), root.join("tiles"), root.clone()],
                false,
                &[],
                &stop
            )
            .unwrap(),
            [
                root.join("tile10.JPG"),
                root.join("tiles/tile2.webp"),
                root.join("source.png"),
                root.join("tile2.webp")
            ]
        );
        for file in files {
            fs::remove_file(root.join(file)).unwrap();
        }
        fs::remove_dir(root.join("tiles/nested")).unwrap();
        fs::remove_dir(root.join("tiles")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
