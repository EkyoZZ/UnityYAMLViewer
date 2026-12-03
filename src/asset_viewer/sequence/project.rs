use super::super::{is_atlas_project, is_bitmap};
use super::{Editor, Mode, atlas};
use crate::localization::tr;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

mod workspace;
pub(in crate::asset_viewer) use workspace::Workspace;

const VERSION: u32 = 1;
const MAX_BYTES: u64 = 16 * 1024 * 1024;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Source {
    path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vertex_limit: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Document {
    version: u32,
    sources: Vec<Source>,
    packing: atlas::Options,
    export_tpsheet: bool,
    show_bounds: bool,
    folder_files: bool,
    include_subdirectories: bool,
}

impl Document {
    fn capture(editor: &Editor) -> Self {
        Self {
            version: VERSION,
            sources: editor
                .files
                .iter()
                .map(|path| Source {
                    path: path.clone(),
                    vertex_limit: editor.atlas_vertex_limits.get(path).copied(),
                })
                .collect(),
            packing: editor.atlas,
            export_tpsheet: editor.atlas_tpsheet,
            show_bounds: editor.show_image_bounds,
            folder_files: editor.folder_files,
            include_subdirectories: editor.include_subdirectories,
        }
    }

    fn validate(&self) -> Result<(), String> {
        let opts = self.packing;
        if self.version != VERSION {
            return Err(format!("{} ({})", tr("不支持的图集工程版本"), self.version));
        }
        if self.sources.len() > atlas::MAX_SPRITES {
            return Err(tr("单张图集最多支持 4096 张图片。").into());
        }
        if !(4..=64).contains(&opts.max_vertices)
            || !opts.valid_dimensions()
            || [opts.premultiply_alpha, opts.alpha_bleed, opts.clear_transparent_rgb]
                .into_iter().filter(|enabled| *enabled).count() > 1
            || opts.spacing > 64
            || opts.edge_padding > 16
        {
            return Err(tr("图集工程参数无效。").into());
        }
        let mut limits = BTreeMap::new();
        for source in &self.sources {
            if !is_bitmap(&source.path)
                || source.vertex_limit.is_some_and(|v| !(4..=64).contains(&v))
                || limits
                    .insert(&source.path, source.vertex_limit)
                    .is_some_and(|previous| previous != source.vertex_limit)
            {
                return Err(tr("图集工程参数无效。").into());
            }
        }
        Ok(())
    }

    fn inputs(&self) -> (Vec<PathBuf>, BTreeMap<PathBuf, usize>) {
        (
            self.sources.iter().map(|s| s.path.clone()).collect(),
            self.sources
                .iter()
                .filter_map(|s| Some((s.path.clone(), s.vertex_limit?)))
                .collect(),
        )
    }

    fn editor(&self) -> Editor {
        let (files, atlas_vertex_limits) = self.inputs();
        Editor {
            open: true,
            mode: Mode::Atlas,
            files_initialized: true,
            files,
            atlas_vertex_limits,
            atlas: self.packing,
            atlas_tpsheet: self.export_tpsheet,
            show_image_bounds: self.show_bounds,
            folder_files: self.folder_files,
            include_subdirectories: self.include_subdirectories,
            ..Editor::default()
        }
    }

    fn encode(&self, path: &Path) -> Result<Vec<u8>, String> {
        self.validate()?;
        let mut portable = self.clone();
        let folder = path.parent().unwrap_or(Path::new("."));
        for source in &mut portable.sources {
            let absolute = std::path::absolute(&source.path).map_err(|e| e.to_string())?;
            source.path = crate::playlist::relative_path(folder, &absolute);
        }
        let bytes = serde_json::to_vec_pretty(&portable).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(tr("图集工程文件过大。").into());
        }
        Ok(bytes)
    }
}

fn read(path: &Path) -> Result<(Document, Arc<[u8]>), String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(tr("图集工程文件过大。").into());
    }
    let mut document: Document = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    document.validate()?;
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    let folder = path
        .parent()
        .ok_or_else(|| tr("图集工程参数无效。").to_owned())?;
    for source in &mut document.sources {
        source.path = folder.join(&source.path);
    }
    Ok((document, bytes.into()))
}

#[derive(Default)]
pub(super) struct FileState {
    path: Option<PathBuf>,
    disk: Option<Arc<[u8]>>,
    baseline: Option<Document>,
    pub(super) confirm_discard: bool,
}

impl FileState {
    pub(super) fn title(&self) -> String {
        let title = tr("制作图集");
        self.path.as_deref().and_then(Path::file_name).map_or_else(
            || title.to_owned(),
            |name| format!("{title} · {}", name.to_string_lossy()),
        )
    }

    fn save(&mut self, path: &Path, document: Document) -> Result<(), String> {
        if !is_atlas_project(path) {
            return Err(tr("请使用 .uyatlas 后缀保存图集工程。").into());
        }
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let bytes = document.encode(&path)?;
        let overwrite = path.try_exists().map_err(|e| e.to_string())?;
        let tmp = path.with_file_name(format!(
            ".uyatlas-{}-{}.tmp",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        let result = (|| {
            let written = file.write_all(&bytes).and_then(|_| file.sync_all());
            drop(file);
            written.map_err(|e| e.to_string())?;
            if self.path.as_ref() == Some(&path)
                && let Some(expected) = &self.disk
            {
                let current = read(&path).map(|(_, bytes)| bytes);
                if current.as_ref().ok() != Some(expected) {
                    return Err(tr("图集工程已在磁盘更改，请另存为或重新打开。").into());
                }
            }
            if overwrite {
                crate::playlist::replace(&tmp, &path)
            } else {
                crate::playlist::move_new(&tmp, &path)
            }
        })();
        let _ = fs::remove_file(&tmp);
        result?;
        self.disk = Some(bytes.into());
        self.path = Some(path);
        self.baseline = Some(document);
        Ok(())
    }
}

pub(super) fn save_controls(editor: &mut Editor, ui: &mut egui::Ui) {
    let action = ui
        .horizontal_wrapped(|ui| {
            let save = ui.button(tr("保存工程")).clicked();
            let save_as = ui.button(tr("另存为")).clicked();
            if save || save_as { Some(save_as) } else { None }
        })
        .inner;
    let Some(save_as) = action else { return };
    let path = if !save_as && editor.project.path.is_some() {
        editor.project.path.clone()
    } else {
        let current = editor.project.path.as_deref();
        let mut dialog = rfd::FileDialog::new()
            .add_filter(tr("图集工程"), &["uyatlas"])
            .set_file_name(
                current
                    .and_then(Path::file_name)
                    .and_then(|s| s.to_str())
                    .unwrap_or("atlas.uyatlas"),
            );
        if let Some(dir) = current
            .or_else(|| editor.files.first().map(PathBuf::as_path))
            .and_then(Path::parent)
        {
            dialog = dialog.set_directory(dir);
        }
        dialog.save_file().map(|mut path| {
            if path.extension().is_none() {
                path.set_extension("uyatlas");
            }
            path
        })
    };
    if let Some(path) = path {
        let document = Document::capture(editor);
        match editor.project.save(&path, document) {
            Ok(()) => {
                editor.message = format!("{}: {}", tr("已保存"), path.display());
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::new("saved_atlas_project"), path));
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
            Err(error) => editor.message = format!("{}: {error}", tr("保存失败")),
        }
    }
}

pub(super) fn has_unsaved_changes(editor: &Editor) -> bool {
    editor.project.baseline.as_ref() != Some(&Document::capture(editor))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn atlas_project_save_as_roundtrip_and_move_keep_pixels_and_settings() {
        let root = std::env::temp_dir().join(format!("uyatlas-roundtrip-{}", std::process::id()));
        let first = root.join("first");
        let copies = root.join("copies");
        fs::create_dir_all(first.join("sources")).unwrap();
        fs::create_dir_all(&copies).unwrap();
        let red = first.join("sources/red.png");
        let blue = first.join("sources/blue.png");
        RgbaImage::from_pixel(3, 5, Rgba([200, 2, 3, 127]))
            .save(&red)
            .unwrap();
        RgbaImage::from_pixel(2, 4, Rgba([11, 22, 233, 255]))
            .save(&blue)
            .unwrap();
        let mut editor = Editor {
            files: vec![red.clone(), blue.clone(), red.clone()],
            ..Default::default()
        };
        editor.atlas.algorithm = atlas::Algorithm::Polygon;
        editor.atlas.allow_concave = true;
        editor.atlas.alpha_bleed = true;
        editor.atlas.spacing = 5;
        editor.atlas.power_of_two = true;
        editor.atlas.square = true;
        editor.atlas.multiple_of_four = true;
        editor.atlas.min_width = 23;
        editor.atlas.min_height = 31;
        editor.atlas.max_width = 2048;
        editor.atlas.max_height = 512;
        editor.atlas_vertex_limits.insert(red.clone(), 7);
        editor.atlas_tpsheet = false;
        editor.include_subdirectories = true;
        editor.background = crate::asset_viewer::ImageBackground::Custom;
        editor.background_color = Some([12, 30, 41]);
        let doc = Document::capture(&editor);
        let original = first.join("tiles.uyatlas");
        let copy = copies.join("copy.uyatlas");
        let mut state = FileState::default();
        state.save(&original, doc.clone()).unwrap();
        let bytes = fs::read(&original).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(json.get("background").is_none() && json.get("background_rgb").is_none());
        state.save(&copy, doc.clone()).unwrap();
        assert_eq!(bytes, fs::read(&original).unwrap());
        let saved: Document = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(saved.sources[0].path, Path::new("sources/red.png"));
        let blue_pixels =
            atlas::render(&editor.files, editor.atlas, &editor.atlas_vertex_limits).unwrap();
        let verify = |path: &Path| {
            let (doc, _) = read(path).unwrap();
            let restored = doc.editor();
            assert_eq!(Document::capture(&restored), doc);
            assert!(restored.files_initialized && restored.mode == Mode::Atlas);
            assert_eq!(restored.files[0], restored.files[2]);
            assert_eq!(restored.atlas_vertex_limits[&restored.files[0]], 7);
            assert_eq!(restored.atlas, editor.atlas);
            assert!(!restored.atlas_tpsheet);
            assert_eq!(
                atlas::render(
                    &restored.files,
                    restored.atlas,
                    &restored.atlas_vertex_limits
                )
                .unwrap(),
                blue_pixels
            );
        };
        verify(&copy);
        let moved = root.join("moved");
        fs::rename(&first, &moved).unwrap();
        verify(&moved.join("tiles.uyatlas"));
        fs::remove_file(moved.join("sources/red.png")).unwrap();
        let (missing, _) = read(&moved.join("tiles.uyatlas")).unwrap();
        assert_eq!(missing.editor().files.len(), 3);
        let (paths, limits) = missing.inputs();
        assert!(
            atlas::render(&paths, missing.packing, &limits)
                .unwrap_err()
                .contains("red.png")
        );
        for path in [
            moved.join("sources/blue.png"),
            moved.join("tiles.uyatlas"),
            copy,
        ] {
            fs::remove_file(path).unwrap();
        }
        for dir in [moved.join("sources"), moved, copies, root] {
            fs::remove_dir(dir).unwrap();
        }
    }

    #[test]
    fn empty_atlas_and_failed_saves_preserve_the_project_on_disk() {
        let root = std::env::temp_dir().join(format!("uyatlas-save-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("empty.uyatlas");
        let mut state = FileState::default();
        let mut doc = Document::capture(&Editor::default());
        assert!(doc.packing.multiple_of_four);
        assert_eq!(doc.packing.max_vertices, 8);
        state.save(&path, doc.clone()).unwrap();
        assert!(read(&path).unwrap().0.sources.is_empty());
        let mut legacy = serde_json::to_value(&doc).unwrap();
        assert!(doc.packing.alpha_bleed);
        legacy["packing"].as_object_mut().unwrap().remove("allow_concave");
        legacy["packing"].as_object_mut().unwrap().remove("alpha_bleed");
        legacy["packing"].as_object_mut().unwrap().remove("max_vertices");
        let old = serde_json::from_value::<Document>(legacy.clone()).unwrap().packing;
        assert!(!old.alpha_bleed && !old.allow_concave);
        assert_eq!(old.max_vertices, 16);
        legacy["packing"].as_object_mut().unwrap().remove("clear_transparent_rgb");
        assert!(!serde_json::from_value::<Document>(legacy.clone()).unwrap().packing.clear_transparent_rgb);
        legacy["packing"]
            .as_object_mut()
            .unwrap()
            .remove("multiple_of_four");
        assert!(
            !serde_json::from_value::<Document>(legacy)
                .unwrap()
                .packing
                .multiple_of_four
        );
        doc.packing.multiple_of_four = false;
        doc.packing.max_vertices = 64;
        doc.packing.trim = true;
        doc.packing.alpha_bleed = false;
        doc.packing.premultiply_alpha = true;
        state.save(&path, doc.clone()).unwrap();
        let saved = read(&path).unwrap().0.packing;
        assert_eq!(saved.max_vertices, 64);
        assert!(!saved.multiple_of_four);
        assert!(saved.trim && saved.premultiply_alpha && !saved.alpha_bleed);
        doc.packing.clear_transparent_rgb = true;
        assert!(state.save(&path, doc.clone()).is_err());
        doc.packing.premultiply_alpha = false;
        state.save(&path, doc.clone()).unwrap();
        assert!(read(&path).unwrap().0.packing.clear_transparent_rgb);
        let bytes = fs::read(&path).unwrap();
        doc.version += 1;
        assert!(state.save(&path, doc.clone()).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        doc.version = VERSION;
        fs::write(&path, b"external changes").unwrap();
        assert!(state.save(&path, doc.clone()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"external changes");
        assert!(state.save(&root.join("source.png"), doc).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
