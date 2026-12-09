use super::*;
use sha2::{Digest, Sha256};
use std::io::{BufWriter, Cursor, Read, Seek, Write};
use std::sync::mpsc;
mod psd;
pub(super) use psd::SmartObject;

#[derive(PartialEq)]
pub(super) struct FileVersion([u8; 32]);
impl FileVersion {
    pub(super) fn from_bytes(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    fn read(path: &Path) -> Result<Self, String> {
        let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        std::io::copy(&mut file, &mut hash).map_err(|e| e.to_string())?;
        Ok(Self(hash.finalize().into()))
    }
}

// A bitmap owns both drafts. Project previews use a standalone Tile editor.
#[derive(Default)]
pub(in super::super) struct Workspace {
    pub open: bool,
    tile_mode: bool,
    image: Editor,
    tile: Editor,
    loaded_image: bool,
    loading: Option<mpsc::Receiver<Result<OpenedImage, String>>>,
    load_failed: bool,
    seeded_tile: bool,
    model_texture: Option<PathBuf>,
}
pub(super) const MAX_IMAGE_PIXELS: u64 = 16 * 1024 * 1024;
pub(super) const MAX_IMAGE_SIDE: u32 = 8192;

struct OpenedImage {
    pixels: RgbaImage,
    version: FileVersion,
    layers: Vec<Layer>,
    resources: Vec<u8>,
    patterns: Vec<u8>,
    restriction: Option<String>,
    smart_composite_only: bool,
}

fn open_image(path: &Path, max_side: u32) -> Result<OpenedImage, String> {
    const MAX_FILE: u64 = 256 * 1024 * 1024;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len() > MAX_FILE {
        return Err(tr("当前图像超出编辑画布限制。").into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(tr("当前图像超出编辑画布限制。").into());
    }
    let version = FileVersion(Sha256::digest(&bytes).into());
    let cursor = Cursor::new(&bytes);
    let is_psd = super::super::is_psd(path);
    let check_dimensions = |w: u32, h: u32| {
        if w == 0 || h == 0 || w.max(h) > max_side || u64::from(w) * u64::from(h) > MAX_IMAGE_PIXELS
        {
            Err(tr("当前图像超出编辑画布限制。").to_owned())
        } else {
            Ok(())
        }
    };
    if is_psd {
        let header = bytes.get(14..22).ok_or("Truncated PSD header")?;
        let height = u32::from_be_bytes(header[..4].try_into().unwrap());
        let width = u32::from_be_bytes(header[4..].try_into().unwrap());
        check_dimensions(width, height)?;
        let (layers, resources, patterns, restriction) = match psd::decode(&bytes, (width, height)) {
            Ok((layers, resources, patterns, has_unwritten_metadata)) => {
                let mut notices = Vec::new();
                if layers.iter().any(|layer| layer.settings.psd_native_text && layer.settings.text.is_none()) {
                    notices.push(tr("PSD 原生文字以独立像素图层读取，请另存为新文件。"));
                }
                if has_unwritten_metadata {
                    notices.push(tr("已读取 PSD 图层。源文件含额外的 PSD 元数据，请另存为新文件。"));
                }
                let restriction = (!notices.is_empty()).then(|| notices.join("\n"));
                (layers, resources, patterns, restriction)
            }
            Err(reason) => (
                vec![],
                vec![],
                vec![],
                Some(format!(
                    "{}\n{reason}",
                    tr("此 PSD 以合成图打开，请另存为新文件。")
                )),
            ),
        };
        let smart_composite_only = layers.is_empty() && psd::may_contain_smart_objects(&bytes);
        let restriction = if smart_composite_only {
            Some(format!("{}\n{}", tr("无法完整保留智能对象，已停止写入 PSD。"), restriction.unwrap_or_default()))
        } else { restriction };
        let pixels = if let Some(layer) = layers.last() {
            layer.tiles[0].clone()
        } else {
            if !psd::has_merged_preview(&bytes)? {
                return Err(tr("此 PSD 缺少兼容合成图。").into());
            }
            super::super::psd::decode(cursor)?
        };
        return Ok(OpenedImage {
            pixels,
            version,
            layers,
            resources,
            patterns,
            restriction,
            smart_composite_only,
        });
    }
    let pixels = {
        let format = image::ImageFormat::from_path(path).map_err(|e| e.to_string())?;
        let (width, height) = image::ImageReader::with_format(cursor.clone(), format)
            .into_dimensions()
            .map_err(|e| e.to_string())?;
        check_dimensions(width, height)?;
        let mut reader = image::ImageReader::with_format(cursor, format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(max_side);
        limits.max_image_height = Some(max_side);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        reader.decode().map_err(|e| e.to_string())?.into_rgba8()
    };
    let restriction = (!flat_source_editable(path, &bytes))
        .then(|| tr("此图含动画或高位深数据，当前画面可另存为新文件。").to_owned());
    let layers = vec![];
    let resources = vec![];
    Ok(OpenedImage {
        pixels,
        version,
        layers,
        resources,
        patterns: vec![],
        restriction,
        smart_composite_only: false,
    })
}

impl Workspace {
    pub(in super::super) fn open_model(&mut self, model: &Path, texture: &Path, textures:&[(usize,PathBuf)]) {
        if self.image.model.as_ref().is_some_and(|document|document.path==model) {
            self.open=true;
            self.tile_mode=false;
            self.image.model_mode=true;
            return;
        }
        self.open_image_tab(texture);
        self.tile_mode = false;
        self.image.attach_model(model);
        if let Some(document)=&mut self.image.model {
            document.surface.slot=textures.iter().find(|(slot,path)|path==texture&&document.surface.has_slot(*slot)).map_or(0,|(slot,_)|*slot);
            for (slot,path) in textures {
                if !document.surface.has_slot(*slot){continue;}
                document.slot_paths.insert(*slot,path.clone());
                match open_image(path,MAX_IMAGE_SIDE) {
                    Ok(doc)=>{
                        let mut editor=Editor::default();
                        editor.apply_opened_image(path,doc);
                        document.surface.bind_slot_texture(*slot,&editor.composite(0));
                        if *slot!=document.surface.slot && !same_file(path,texture) && !document.slots.values().any(|editor|editor.image_target.as_ref().is_some_and(|other|same_file(path,other))) {document.slots.insert(*slot,editor);}
                    },
                    Err(error)=>self.image.message=format!("mat{slot}: {error}"),
                }
            }
        }
    }
    pub(in super::super) fn open_image_tab(&mut self, path: &Path) {
        if !self.active()
            && self.image.image_target.as_deref().is_some_and(|target| !same_file(path, target))
        {
            self.image = Editor::default();
            self.loaded_image = false;
            self.load_failed = false;
        }
        self.open = true;
    }

    pub(in super::super) fn active(&self) -> bool {
        self.open || self.image.changed || self.tile.changed || self.image.model.as_ref()
            .is_some_and(|model|model.slots.values().any(|editor|editor.changed))
    }
    pub(in super::super) fn take_saved(&mut self) -> Option<std::path::PathBuf> {
        self.image.image_saved.take()
    }
    pub(in super::super) fn show(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
        source: Option<&RgbaImage>,
    ) {
        if !self.open {
            return;
        }
        let current = self.model_texture.clone().unwrap_or_else(||path.to_owned());
        let path = current.as_path();
        let max_side = MAX_IMAGE_SIDE.min(ctx.input(|i| i.max_texture_side) as u32);
        let eligible = (source.is_none() && (super::super::is_psd(path) || self.image.model_mode))
            || source.is_some_and(|im| {
                im.width().max(im.height()) <= max_side
                    && u64::from(im.width()) * u64::from(im.height()) <= MAX_IMAGE_PIXELS
            });
        if !self.tile_mode && !self.loaded_image && !self.load_failed {
            self.image.plain_image = true;
            if !eligible {
                self.image.message = tr("当前图像超出编辑画布限制。").into();
            } else if self.loading.is_none() {
                let (tx, rx) = mpsc::sync_channel(1);
                self.loading = Some(rx);
                let file = path.to_owned();
                let ctx = ctx.clone();
                self.image.message = tr("正在读取图像").into();
                std::thread::spawn(move || {
                    let result = open_image(&file, max_side);
                    let _ = tx.send(result);
                    ctx.request_repaint_of(egui::ViewportId(egui::Id::new(("pixel_tile", &file))));
                    ctx.request_repaint();
                });
            }
            if let Some(result) = self.loading.as_ref().and_then(|rx| match rx.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(tr("读取失败").into())),
            }) {
                self.loading = None;
                match result {
                    Ok(doc) => {
                        self.image.apply_opened_image(path,doc);
                        let pixels=self.image.composite(0);
                        if let Some(model)=&mut self.image.model {
                            model.slot_paths.insert(model.surface.slot,path.to_owned());
                            model.binding_stamp=None;
                            model.surface.bind_texture(&pixels);
                        }
                        self.loaded_image = true;
                    }
                    Err(error) => {
                        self.load_failed = true;
                        self.image.message = error;
                    }
                }
            }
        }
        if self.tile_mode && !self.seeded_tile {
            if let Some(im) = source {
                if im.width().max(im.height()) <= MAX_SIDE
                    && im.width() % 2 == 0
                    && im.height() % 2 == 0
                {
                    self.tile.diamond = false;
                    self.tile.set_single_tile(im.clone());
                } else {
                    self.tile.message =
                        tr("原图不符合 Tile 尺寸限制，已打开独立的空白 Tile 画布。").into();
                }
            }
            self.seeded_tile = true;
        }
        let was_tile = self.tile_mode;
        let slot_dirty=self.image.model.as_ref().is_some_and(|model|model.slots.values().any(|editor|editor.changed));
        if was_tile { self.tile.model = self.image.model.take(); self.tile.model_mode=self.image.model_mode; }
        let (active, other) = if was_tile {
            (&mut self.tile, &self.image)
        } else {
            (&mut self.image, &self.tile)
        };
        active.open = true;
        active.show_window(
            ctx,
            path,
            source,
            Some(&mut self.tile_mode),
            other.changed || slot_dirty,
            !was_tile && !self.loaded_image,
        );
        let closed = !active.open;
        let discarded = active.discard_requested;
        let texture_request=active.model_texture_request.take();
        let discard_texture=std::mem::take(&mut active.model_texture_discard);
        if was_tile { self.image.model = self.tile.model.take(); self.image.model_mode=self.tile.model_mode; }
        if let Some(texture)=texture_request {
            self.image.finish_stroke();
            if self.image.changed && !discard_texture {
                self.image.model_texture_pending=Some(texture);
            } else {
                let mut model=self.image.model.take();
                if let Some(model)=&mut model {
                    let current=model.surface.slot;
                    let alias=model.slot_paths.iter().find(|(slot,path)|**slot!=current&&model.slot_paths.get(&current).is_some_and(|other|same_file(path,other))).map(|(&slot,_)|slot);
                    if let Some(alias)=alias {model.slots.insert(alias,std::mem::take(&mut self.image));}
                }
                self.image=Editor::default();
                self.image.model=model;
                self.image.model_mode=true;
                self.model_texture=Some(texture);
                self.loaded_image=false;
                self.loading=None;
                self.load_failed=false;
                self.tile_mode=false;
                ctx.request_repaint();
            }
        }
        self.switch_model_slot();
        if discarded {
            *self = Self::default();
            return;
        }
        if closed {
            // A saved PNG is flat. Keep editable layers in memory while this bitmap tab is open.
            self.open = false;
            self.tile_mode = false;
        } else if was_tile != self.tile_mode {
            let active = if was_tile { &mut self.tile } else { &mut self.image };
            active.finish_stroke();
            active.layer_detail = None;
            active.text_dialog = None;
            active.open = false;
            ctx.request_repaint();
            ctx.request_repaint_of(egui::ViewportId(egui::Id::new(("pixel_tile", path))));
        }
    }

    fn switch_model_slot(&mut self) {
        if !self.image.model.as_ref().is_some_and(|model|model.switch_ready) {return;}
        let mut model=self.image.model.take().unwrap();
        let Some(slot)=model.pending_slot.take() else {
            model.switch_ready=false;
            self.image.model=Some(model);
            return;
        };
        model.switch_ready=false;
        self.image.finish_stroke();
        if model.slot_paths.get(&slot).zip(model.slot_paths.get(&model.surface.slot)).is_some_and(|(a,b)|same_file(a,b)) {
            model.surface.slot=slot;model.binding_stamp=None;
            self.image.model=Some(model);
            return;
        }
        model.surface.bind_texture(&self.image.composite(0));
        let old_slot=model.surface.slot;
        let mode=self.image.model_mode;
        let dimensions=self.image.pixels.dimensions();
        let previous=std::mem::take(&mut self.image);
        let key=model.slots.keys().find(|key|model.slot_paths.get(key).zip(model.slot_paths.get(&slot)).is_some_and(|(a,b)|same_file(a,b))).copied().unwrap_or(slot);
        let next=model.slots.remove(&key).unwrap_or_else(|| {
            let mut editor=Editor::default();
            let pixels=model.surface.slot_texture(slot).unwrap_or_else(||std::sync::Arc::new(
                RgbaImage::from_pixel(dimensions.0,dimensions.1,Rgba([255;4]))));
            editor.init_image(&pixels);
            editor
        });
        model.slots.insert(old_slot,previous);
        model.surface.slot=slot;
        model.binding_stamp=None;
        self.image=next;
        self.image.model=Some(model);
        self.image.model_mode=mode;
        self.model_texture=self.image.image_target.clone();
        self.loaded_image=true;
        self.loading=None;
        self.load_failed=false;
        self.tile_mode=false;
    }
}

impl Editor {
    fn apply_opened_image(&mut self,path:&Path,doc:OpenedImage){
        self.init_image(&doc.pixels);
        self.image_target = Some(path.to_owned());
        self.image_version = Some(doc.version);
        self.fx_light = psd::global_light(&doc.resources);
        self.psd_resources = doc.resources;
        self.psd_patterns = doc.patterns;
        self.image_readonly = doc.restriction.is_some();
        self.image_source_protected = self.image_readonly;
        self.smart_composite_only = doc.smart_composite_only;
        self.psd_smart_sources = doc.layers.iter().filter_map(|l| l.settings.smart.as_ref())
            .map(|s| s.source_id().map(<[u8]>::to_vec)).collect();
        self.message = doc.restriction.unwrap_or_default();
        if let Some(i) = doc.layers.len().checked_sub(1) {
            self.tiles = doc.layers[i].tiles.clone();
            self.pixels = self.tiles[0].clone();
            self.layers = doc.layers;
            self.active_layer = i;
            self.selected_layers = vec![i];
            self.layer_anchor = i;
        }
        self.revision=self.revision.wrapping_add(1);
        self.invalidate_textures();
    }

    pub(super) fn smart_rasterize_confirmation(&mut self, ui: &egui::Ui) {
        let Some(index) = self.pending_smart_rasterize else { return; };
        let Some(layer) = self.layers.get(index) else { self.pending_smart_rasterize = None; return; };
        let (answer, dismissed) = editor_confirmation_response(
            ui, egui::Modal::new(ui.id().with("smart_rasterize")), tr("栅格化智能对象"), &layer.name,
            tr("取消"), tr("栅格化"), layer.settings.smart.is_some() && !layer.locked && !self.ancestor_locked(index),
            |ui| { ui.label(tr("将以当前画布内的像素替换此智能对象。保存后，该图层将失去与源内容的关联。此操作可撤销。")); },
        );
        if dismissed || answer.is_some() { self.pending_smart_rasterize = None; }
        if !dismissed && answer == Some(true) { self.rasterize_smart(index); }
    }

    fn rasterize_smart(&mut self, index: usize) {
        if !self.layers.get(index).is_some_and(|l| l.settings.smart.is_some() && !l.locked) || self.ancestor_locked(index) {
            return;
        }
        self.record_layer_change();
        let p = &mut self.layers[index].settings;
        p.smart = None;
        p.smart_offset = [0; 2];
        // Layer source (lnsr) identifies a placed layer; emit standard raster metadata.
        p.psd_metadata.clear();
    }

    pub(super) fn init_image(&mut self, im: &RgbaImage) {
        self.path_tool.clear_selection();
        self.psd_patterns.clear();
        self.psd_smart_sources.clear();
        self.smart_composite_only = false;
        self.pending_smart_rasterize = None;
        self.guides.clear();
        self.inline_text = None;
        self.plain_image = true;
        self.image_alpha = true;
        self.image_size_draft = None;
        self.diamond = false;
        self.wrap = false;
        self.grid = false;
        self.width = im.width();
        self.height = im.height();
        self.footprint = [im.width(), im.height()];
        self.pixels = im.clone();
        self.tiles = vec![im.clone()];
        self.layers = vec![Layer {
            settings: Default::default(),
            name: tr("图像").into(),
            visible: true,
            locked: false,
            material: false,
            tiles: vec![im.clone()],
        }];
        self.active_layer = 0;
        self.selected_layers = vec![0];
        self.layer_anchor = 0;
        self.zoom = (760. / im.width().max(im.height()) as f32).clamp(0.05, 1.);
        self.invalidate_textures();
    }
    pub(super) fn layer_budget(&self) -> usize {
        if self.plain_image {
            128 * 1024 * 1024
        } else {
            LAYER_BYTES
        }
    }
    pub(super) fn image_controls(&mut self, ui: &mut egui::Ui, path: &Path) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.changed && (!self.image_readonly || self.model.is_some()) && (self.image_version.is_some() || self.model.is_some()),
                    egui::Button::new(tr("保存")),
                )
                .clicked()
            {
                let draft=self.model.is_some() && self.image_target.as_ref().is_some_and(|p|!super::super::is_psd(p));
                self.save_image(path, draft);
            }
            if ui.button(tr("另存为")).clicked() {
                self.save_image(path, true);
            }
            ui.checkbox(&mut self.image_alpha, tr("透明度"));
        });
        if !self.image_alpha {
            let [r, g, b, _] = self.drawing_background;
            ui.small(format!(
                "{}  #{r:02X}{g:02X}{b:02X}",
                tr("普通图片使用背景色填充透明区域，PSD 保留透明度。")
            ));
        }
        self.image_size_controls(ui);
        self.layer_controls(ui);
        self.background_controls(ui);
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }
    pub(super) fn save_image(&mut self, source: &Path, choose_path: bool) {
        let choose_path=choose_path || (self.model.is_some() &&
            self.image_target.as_ref().is_none_or(|path|!super::super::is_psd(path)));
        self.finish_stroke();
        if !choose_path && !self.changed {
            return;
        }
        self.sync_layer();
        let current = self.image_target.as_deref().unwrap_or(source);
        let dest = if choose_path {
            let name = current.file_stem().unwrap_or_default().to_string_lossy();
            let psd_label = if self.layers.iter().any(|layer| layer.settings.smart.is_some()) {
                tr("PSD（保留智能对象）")
            } else if psd::needs_merged(self) {
                tr("PSD（合成图）")
            } else {
                tr("PSD（像素图层）")
            };
            let extension = super::super::extension(current);
            let jpeg_extensions = if extension == "jpeg" { ["jpeg", "jpg"] } else { ["jpg", "jpeg"] };
            let mut formats = [
                ("PNG", &["png"][..]),
                (psd_label, &["psd"][..]),
                ("JPEG", &jpeg_extensions[..]),
                ("WebP", &["webp"][..]),
                ("BMP", &["bmp"][..]),
                ("TGA", &["tga"][..]),
            ];
            if let Some(index) = formats.iter().position(|(_, extensions)| extensions.contains(&extension.as_str())) {
                formats[..=index].rotate_right(1);
            }
            if self.model.is_some() && extension!="psd" {
                if let Some(index)=formats.iter().position(|(_, extensions)| extensions.contains(&"psd")) {
                    formats[..=index].rotate_right(1);
                }
            }
            let mut dialog = rfd::FileDialog::new()
                .set_directory(current.parent().unwrap_or(Path::new(".")))
                .set_file_name(format!("{name}-edited"));
            for (label, extensions) in formats {
                dialog = dialog.add_filter(label, extensions);
            }
            let Some(p) = dialog.save_file() else {
                return;
            };
            p
        } else {
            current.to_owned()
        };
        let same = same_file(current, &dest);
        if (same && self.image_readonly)
            || (self.image_source_protected && same_file(source, &dest))
        {
            self.message = tr("请另存到其他文件，保留源图片。").into();
            return;
        }
        let ext = super::super::extension(&dest);
        if ext == "psd" && psd::needs_merged(self) && same && !self.image_saved_as_merged_psd {
            self.message = tr("当前效果需合并后导出 PSD，请另存为新文件。").into();
            return;
        }
        let expected = if same {
            self.image_version.as_ref()
        } else {
            None
        };
        if same && expected.is_none() {
            self.message = tr("图片已被其他程序修改，请重载后重试。").into();
            return;
        }
        match write_image(&dest, expected, |f| self.encode_image(f, &ext)) {
            Ok(version) => {
                self.image_version = Some(version);
                self.image_target = Some(dest.clone());
                self.image_readonly = false;
                self.image_saved_as_merged_psd = ext == "psd" && psd::needs_merged(self);
                self.image_saved = Some(dest.clone());
                self.changed = false;
                self.message = format!("{} · {}", tr("已保存"), dest.display());
            }
            Err(err) => self.message = err.to_string(),
        }
    }
    pub(super) fn encode_image(&self, writer: &mut (impl Write + Seek), ext: &str) -> Result<(), String> {
        let mut out = self.composite(0);
        if ext == "psd" {
            return psd::write(writer, self, &out);
        }
        if !self.image_alpha {
            let [r, g, b, _] = self.drawing_background;
            fill_transparency(&mut out, [r, g, b]);
        }
        write_flat(writer, ext, &out, self.image_alpha)
    }
}
fn flat_source_editable(path: &Path, bytes: &[u8]) -> bool {
    use image::ImageDecoder;
    let r = Cursor::new(bytes);
    match super::super::extension(path).as_str() {
        "png" => image::codecs::png::PngDecoder::new(r).is_ok_and(|d| {
            d.is_apng().is_ok_and(|a| !a)
                && d.original_color_type().bits_per_pixel()
                    <= 8 * d.original_color_type().channel_count() as u16
        }),
        "webp" => image::codecs::webp::WebPDecoder::new(r).is_ok_and(|d| !d.has_animation()),
        _ => true,
    }
}
fn fill_transparency(image: &mut RgbaImage, background: [u8; 3]) {
    for pixel in image.pixels_mut() {
        let a = u32::from(pixel[3]);
        for c in 0..3 {
            pixel[c] = ((u32::from(pixel[c]) * a + u32::from(background[c]) * (255 - a) + 127)
                / 255) as u8;
        }
        pixel[3] = 255;
    }
}

fn write_flat(
    out: &mut (impl Write + Seek),
    ext: &str,
    image: &RgbaImage,
    alpha: bool,
) -> Result<(), String> {
    let format = image::ImageFormat::from_extension(ext)
        .filter(|f| {
            matches!(
                f,
                image::ImageFormat::Png
                    | image::ImageFormat::Jpeg
                    | image::ImageFormat::WebP
                    | image::ImageFormat::Bmp
                    | image::ImageFormat::Tga
            )
        })
        .ok_or_else(|| tr("不支持的图像保存格式").to_owned())?;
    if format == image::ImageFormat::Jpeg {
        let rgb = image::RgbImage::from_fn(image.width(), image.height(), |x, y| {
            let p = image.get_pixel(x, y);
            let a = u32::from(p[3]);
            image::Rgb(std::array::from_fn(|i| {
                ((u32::from(p[i]) * a + 255 * (255 - a) + 127) / 255) as u8
            }))
        });
        image::codecs::jpeg::JpegEncoder::new_with_quality(out, 95)
            .encode_image(&rgb)
            .map_err(|e| e.to_string())
    } else if !alpha {
        let rgb = image::RgbImage::from_fn(image.width(), image.height(), |x, y| {
            let [r, g, b, _] = image.get_pixel(x, y).0;
            image::Rgb([r, g, b])
        });
        rgb.write_to(out, format).map_err(|e| e.to_string())
    } else {
        image.write_to(out, format).map_err(|e| e.to_string())
    }
}
pub(super) fn write_image(
    path: &Path,
    expected: Option<&FileVersion>,
    encode: impl FnOnce(&mut BufWriter<std::fs::File>) -> Result<(), String>,
) -> Result<FileVersion, String> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let staging = path.with_file_name(format!(".uyimage-{}-{id}.tmp", std::process::id()));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staging)
        .map_err(|e| e.to_string())?;
    let result = (|| {
        let mut out = BufWriter::new(file);
        encode(&mut out)?;
        out.flush()
            .and_then(|_| out.get_ref().sync_all())
            .map_err(|e| e.to_string())?;
        drop(out);
        let version = FileVersion::read(&staging)?;
        if let Some(original) = expected {
            if &FileVersion::read(path)? != original {
                return Err(tr("图片已被其他程序修改，请重载后重试。").into());
            }
        }
        std::fs::rename(&staging, path).map_err(|e| e.to_string())?;
        Ok(version)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&staging);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Set UYAV_MODEL_SWITCH_FBX to a local FBX model with two materials"]
    fn model_slots_inherit_bindings_and_loaded_texture_updates_without_slot_switch() {
        let model=PathBuf::from(std::env::var_os("UYAV_MODEL_SWITCH_FBX").unwrap());
        let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("model-slot-refresh-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let first=root.join("first.png");let second=root.join("second.png");let replacement=root.join("replacement.png");
        for (path,color) in [(&first,[255,0,0,255]),(&second,[0,0,255,128]),(&replacement,[0,255,0,255])] {
            RgbaImage::from_pixel(8,8,Rgba(color)).save(path).unwrap();
        }
        let mut workspace=Workspace::default();
        workspace.open_model(&model,&first,&[(0,first.clone()),(1,second.clone())]);
        let document=workspace.image.model.as_ref().expect("FBX loads");
        assert!(document.surface.has_slot(1));
        assert_eq!(document.surface.slot_texture(0).unwrap().get_pixel(0,0).0,[255,0,0,255]);
        assert_eq!(document.surface.slot_texture(1).unwrap().get_pixel(0,0).0,[0,0,255,128]);
        assert_eq!(document.slots[&1].image_target.as_deref(),Some(second.as_path()));
        let mut shared=Workspace::default();
        shared.open_model(&model,&first,&[(0,first.clone()),(1,first.clone())]);
        shared.image.init_image(&RgbaImage::from_pixel(8,8,Rgba([255,0,0,255])));
        shared.image.image_target=Some(first.clone());
        assert!(shared.image.insert_empty_layer(false));
        shared.image.color=[20,200,30,255];shared.image.brush_size=1;shared.image.soft_brush=false;
        shared.image.plane_stroke((0,0),(0,0),false);
        shared.image.finish_stroke();
        assert!(shared.image.changed,"Painting establishes an unsaved shared draft");
        let revision=shared.image.revision;
        let active_layer=shared.image.active_layer;
        {let document=shared.image.model.as_mut().unwrap();document.pending_slot=Some(1);document.switch_ready=true;}
        shared.switch_model_slot();
        assert_eq!(shared.image.model.as_ref().unwrap().surface.slot,1);
        assert_eq!(shared.image.layers.len(),2,"Same texture keeps the actual editor rather than a copy");
        assert_eq!(shared.image.active_layer,active_layer);
        assert_eq!(shared.image.revision,revision);
        assert!(shared.image.changed);
        assert!(shared.image.model.as_ref().unwrap().slots.is_empty());
        let document=workspace.image.model.take();
        workspace.image=Editor::default();workspace.image.model=document;workspace.image.model_mode=true;
        workspace.model_texture=Some(replacement.clone());
        let(tx,rx)=mpsc::sync_channel(1);tx.send(open_image(&replacement,MAX_IMAGE_SIDE)).unwrap();
        workspace.loading=Some(rx);
        let ctx=egui::Context::default();ctx.set_embed_viewports(true);
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,600.))),..Default::default()},|ctx|workspace.show(ctx,&first,None));
        assert!(workspace.loaded_image);
        let document=workspace.image.model.as_ref().unwrap();
        assert_eq!(document.surface.slot,0);
        assert_eq!(document.surface.slot_texture(0).unwrap().get_pixel(0,0).0,[0,255,0,255]);
        assert_eq!(document.surface.slot_texture(1).unwrap().get_pixel(0,0).0,[0,0,255,128]);
        for path in [first,second,replacement]{std::fs::remove_file(path).unwrap();}
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    #[ignore = "Set UYAV_MODEL_SWITCH_FBX to a local FBX model"]
    fn model_zoom_drag_presets_and_fit_use_the_camera_without_changing_image_zoom() {
        fn frame(ctx:&egui::Context,w:&mut Workspace,events:Vec<egui::Event>)->Vec<(String,Pos2)> {
            let out=crate::egui_compat::run_headless(&ctx, egui::RawInput {
                screen_rect:Some(Rect::from_min_size(Pos2::ZERO,egui::vec2(1200.,850.))),
                focused:true,events,..Default::default()
            },|ctx|w.show(ctx,Path::new("zoom-draft.psd"),None));
            out.shapes.iter().filter_map(|s|match &s.shape {
                egui::Shape::Text(t)=>Some((t.galley.job.text.clone(),t.pos+t.galley.size()*0.5)),_=>None
            }).collect()
        }
        fn click(ctx:&egui::Context,w:&mut Workspace,label:&str) {
            let mut pos=None;
            for _ in 0..4 {
                pos=frame(ctx,w,vec![]).into_iter().rev().find(|(t,_)|t==label).map(|(_,p)|p);
                if pos.is_some(){break;}
            }
            let pos=pos.unwrap_or_else(||panic!("Missing {label}"));
            for pressed in [true,false] { frame(ctx,w,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton {
                pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE,
            }]);}
        }
        let ctx=egui::Context::default();ctx.set_embed_viewports(true);
        let mut w=Workspace::default();w.open=true;w.loaded_image=true;
        w.image.init_image(&RgbaImage::from_pixel(32,32,Rgba([10,20,30,255])));
        w.image.attach_model(&PathBuf::from(std::env::var_os("UYAV_MODEL_SWITCH_FBX").unwrap()));
        assert!(w.image.model.is_some(),"{}",w.image.message);
        w.image.zoom=0.5;w.image.tool=Tool::Zoom;
        let original=w.image.composite(0);
        for _ in 0..3 {frame(&ctx,&mut w,vec![]);}
        let start=egui::pos2(650.,450.);let end=start+egui::vec2(60.,0.);
        frame(&ctx,&mut w,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton {
            pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE,
        }]);
        frame(&ctx,&mut w,vec![egui::Event::PointerMoved(end)]);
        frame(&ctx,&mut w,vec![egui::Event::PointerButton {
            pos:end,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE,
        }]);
        assert!(w.image.current_zoom()>1.1);
        assert_eq!(w.image.zoom,0.5);
        let value=format!("{:.2}",w.image.current_zoom()*100.);
        click(&ctx,&mut w,&format!("{}%",value.trim_end_matches('0').trim_end_matches('.')));
        click(&ctx,&mut w,"200%");
        assert_eq!(w.image.current_zoom(),2.);
        click(&ctx,&mut w,"Image");assert_eq!(w.image.current_zoom(),0.5);
        click(&ctx,&mut w,"Model");assert_eq!(w.image.current_zoom(),2.);
        click(&ctx,&mut w,tr("适应画布"));assert_eq!(w.image.current_zoom(),1.);
        assert_eq!(w.image.zoom,0.5);
        assert_eq!(w.image.composite(0),original);
        assert!(!w.image.changed && w.image.undo.is_empty());
    }

    #[test]
    fn material_slots_keep_independent_documents_and_confirm_before_switching() {
        fn frame(ctx:&egui::Context,w:&mut Workspace,path:&Path,events:Vec<egui::Event>)->Vec<(String,Pos2)> {
            let out=crate::egui_compat::run_headless(&ctx, egui::RawInput {
                screen_rect:Some(Rect::from_min_size(Pos2::ZERO,egui::vec2(1200.,850.))),
                focused:true,events,..Default::default()
            },|ctx|w.show(ctx,path,None));
            out.shapes.iter().filter_map(|s|match &s.shape {
                egui::Shape::Text(t)=>Some((t.galley.job.text.clone(),t.pos+t.galley.size()*0.5)),_=>None
            }).collect()
        }
        fn choose(ctx:&egui::Context,w:&mut Workspace,path:&Path,label:&str) {
            let mut pos=None;
            for _ in 0..4 {
                pos=frame(ctx,w,path,vec![]).into_iter().find(|(t,_)|t==label).map(|(_,p)|p);
                if pos.is_some(){break;}
            }
            let pos=pos.unwrap_or_else(||panic!("Missing {label}"));
            for pressed in [true,false] {
                frame(ctx,w,path,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton {
                    pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE
                }]);
            }
        }
        let ctx=egui::Context::default();
        ctx.set_embed_viewports(true);
        let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("material-slots-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let model=root.join("two-materials.fbx");
        std::fs::write(&model,r#"; FBX 7.4.0 project file
FBXHeaderExtension: {
 FBXHeaderVersion: 1003
 FBXVersion: 7400
}
Objects: {
 Geometry: 1, "Geometry::Triangle", "Mesh" {
  Vertices: *9 { a: -1,-1,0,1,-1,0,0,1,0 }
  PolygonVertexIndex: *3 { a: 0,1,-3 }
 }
 Model: 2, "Model::Triangle", "Mesh" { Version: 232 }
 Geometry: 5, "Geometry::Other", "Mesh" {
  Vertices: *9 { a: 2,-1,0,4,-1,0,3,1,0 }
  PolygonVertexIndex: *3 { a: 0,1,-3 }
 }
 Model: 6, "Model::Other", "Mesh" { Version: 232 }
 Material: 3, "Material::First", "" { Version: 102 }
 Material: 4, "Material::Second", "" { Version: 102 }
}
Connections: {
 C: "OO",1,2
 C: "OO",2,0
 C: "OO",3,2
 C: "OO",5,6
 C: "OO",6,0
 C: "OO",4,6
}
"#).unwrap();
        let path=root.join("first.psd");
        let mut w=Workspace::default();
        w.open=true;w.loaded_image=true;
        w.image.init_image(&RgbaImage::from_pixel(16,16,Rgba([10,20,30,255])));
        w.image.image_target=Some(path.clone());
        w.image.attach_model(&model);
        assert!(w.image.model.is_some(),"{}",w.image.message);
        let mut original=Cursor::new(Vec::new());
        w.image.encode_image(&mut original,"psd").unwrap();
        std::fs::write(&path,original.get_ref()).unwrap();
        w.image.image_version=Some(FileVersion::from_bytes(original.get_ref()));
        w.image.tool=Tool::Brush;w.image.soft_brush=false;w.image.brush_size=1;
        w.image.color=[230,10,40,255];
        w.image.plane_stroke((0,0),(0,0),false);w.image.finish_stroke();
        let first=w.image.composite(0);
        assert!(w.image.changed);
        w.image.model.as_mut().unwrap().pending_slot=Some(1);
        choose(&ctx,&mut w,&path,tr("取消"));
        assert_eq!(w.image.model.as_ref().unwrap().surface.slot,0);
        assert_eq!(w.image.composite(0),first);
        w.image.model.as_mut().unwrap().pending_slot=Some(1);
        choose(&ctx,&mut w,&path,tr("保存并切换"));
        assert_eq!(w.image.model.as_ref().unwrap().surface.slot,1);
        assert!(w.image.image_target.is_none());
        assert!(w.image.undo.is_empty());
        assert_eq!(open_image(&path,MAX_IMAGE_SIDE).unwrap().layers[0].tiles[0],first);
        let second_path=root.join("second.psd");
        let mut second_file=Cursor::new(Vec::new());
        w.image.encode_image(&mut second_file,"psd").unwrap();
        std::fs::write(&second_path,second_file.into_inner()).unwrap();
        w.image.model_texture_request=Some(second_path.clone());
        frame(&ctx,&mut w,&path,vec![]);
        let (tx,rx)=mpsc::channel();
        tx.send(Ok(open_image(&second_path,MAX_IMAGE_SIDE).unwrap())).unwrap();
        w.loading=Some(rx);
        frame(&ctx,&mut w,&path,vec![]);
        assert!(w.loaded_image);
        assert_eq!(w.image.image_target.as_ref(),Some(&second_path));
        let empty=w.image.composite(0);
        w.image.color=[30,200,90,255];
        w.image.tool=Tool::Brush;w.image.soft_brush=false;w.image.brush_size=1;
        w.image.plane_stroke((2,2),(2,2),false);w.image.finish_stroke();
        let second=w.image.composite(0);
        assert_ne!(second,empty);
        w.image.model.as_mut().unwrap().pending_slot=Some(0);
        choose(&ctx,&mut w,&path,tr("暂不保存"));
        assert_eq!(w.image.model.as_ref().unwrap().surface.slot,0);
        assert_eq!(w.image.composite(0),first);
        assert!(!w.image.changed);
        assert_eq!(w.image.image_target.as_ref(),Some(&path));
        w.image.model.as_mut().unwrap().pending_slot=Some(1);
        frame(&ctx,&mut w,&path,vec![]);
        assert_eq!(w.image.model.as_ref().unwrap().surface.slot,1);
        assert!(w.image.changed);
        assert_eq!(w.image.composite(0),second);
        assert_eq!(w.image.image_target.as_ref(),Some(&second_path));
        w.image.history(false);assert_eq!(w.image.composite(0),empty);
        w.image.history(true);assert_eq!(w.image.composite(0),second);
        // An external edit makes saving fail. The current slot and draft stay active.
        std::fs::write(&second_path,b"external change").unwrap();
        w.image.model.as_mut().unwrap().pending_slot=Some(0);
        choose(&ctx,&mut w,&path,tr("保存并切换"));
        assert_eq!(w.image.model.as_ref().unwrap().surface.slot,1);
        assert!(w.image.changed && !w.image.message.is_empty());
        assert_eq!(w.image.composite(0),second);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(second_path).unwrap();
        std::fs::remove_file(model).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    #[ignore = "Set UYAV_MODEL_SWITCH_FBX to a local FBX model"]
    fn image_model_tabs_share_layers_undo_and_reopened_psd() {
        fn frame(ctx: &egui::Context, workspace: &mut Workspace, path: &Path, events: Vec<egui::Event>) -> Vec<(String, Pos2)> {
            let output=crate::egui_compat::run_headless(&ctx, egui::RawInput {
                screen_rect:Some(Rect::from_min_size(Pos2::ZERO,egui::vec2(1200.,850.))),
                focused:true,events,..Default::default()
            },|ctx|workspace.show(ctx,path,None));
            output.shapes.iter().filter_map(|s|match &s.shape {
                egui::Shape::Text(t)=>Some((t.galley.job.text.clone(),t.pos+t.galley.size()*0.5)),
                _=>None,
            }).collect()
        }
        fn tab(ctx:&egui::Context, workspace:&mut Workspace, path:&Path, name:&str) {
            let mut labels=frame(ctx,workspace,path,vec![]);
            for _ in 0..3 {
                if labels.iter().any(|(text,_)|text==name) { break; }
                labels=frame(ctx,workspace,path,vec![]);
            }
            let pos=labels.iter().find(|(text,_)|text==name).unwrap_or_else(||panic!("Missing {name}: {labels:?}")).1;
            frame(ctx,workspace,path,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton {
                pos,button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE,
            }]);
            frame(ctx,workspace,path,vec![egui::Event::PointerButton {
                pos,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE,
            }]);
        }
        let ctx=egui::Context::default();
        ctx.set_embed_viewports(true);
        let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("model-tabs-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path=root.join("layers.psd");
        let model=PathBuf::from(std::env::var_os("UYAV_MODEL_SWITCH_FBX").unwrap());
        let mut workspace=Workspace::default();
        workspace.open=true;
        workspace.loaded_image=true;
        workspace.image.init_image(&RgbaImage::from_pixel(16,16,Rgba([10,20,30,255])));
        workspace.image.image_target=Some(path.clone());
        workspace.image.layers[0].name="Base".into();
        workspace.image.layers[0].visible=false;
        assert!(workspace.image.insert_empty_layer(false));
        workspace.image.layers[1].name="Paint".into();
        workspace.image.layers[1].settings.opacity=63;
        workspace.image.attach_model(&model);
        assert!(workspace.image.model.is_some(),"{}",workspace.image.message);
        workspace.image.model_mode=false;
        workspace.image.tool=Tool::Brush;
        workspace.image.soft_brush=false;
        workspace.image.brush_size=1;
        workspace.image.color=[200,40,60,255];
        let base=workspace.image.composite(0);
        workspace.image.plane_stroke((0,0),(0,0),false);
        workspace.image.finish_stroke();
        let image_paint=workspace.image.composite(0);
        for _ in 0..3 {
            tab(&ctx,&mut workspace,&path,"Model");
            assert!(workspace.image.model_mode && !workspace.tile_mode);
            assert_eq!(workspace.image.layers.len(),2);
            assert_eq!(workspace.image.active_layer,1);
            assert_eq!(workspace.image.composite(0),image_paint);
            workspace.image.history(false);
            assert_eq!(workspace.image.composite(0),base);
            tab(&ctx,&mut workspace,&path,"Image");
            assert!(!workspace.image.model_mode && !workspace.tile_mode);
            workspace.image.history(true);
            assert_eq!(workspace.image.composite(0),image_paint);
        }
        tab(&ctx,&mut workspace,&path,"Model");
        let labels=frame(&ctx,&mut workspace,&path,vec![]);
        let position=|label:&str|labels.iter().find(|(text,_)|text==label).unwrap_or_else(||panic!("Missing {label}")).1;
        let model_name=model.file_name().unwrap().to_string_lossy();
        assert!(position(&model_name).y>position(tr("加载模型")).y);
        assert!(position("layers.psd").y>position(tr("加载贴图")).y);
        assert!((position(&model_name).x-position("Model").x).abs()<300.);
        workspace.image.color=[20,230,90,255];
        workspace.image.plane_stroke((2,2),(2,2),false);
        workspace.image.finish_stroke();
        let both=workspace.image.composite(0);
        tab(&ctx,&mut workspace,&path,"Image");
        workspace.image.history(false);
        assert_eq!(workspace.image.composite(0),image_paint);
        workspace.image.history(true);
        assert_eq!(workspace.image.composite(0),both);
        workspace.image.sync_layer();
        let mut encoded=Cursor::new(Vec::new());
        workspace.image.encode_image(&mut encoded,"psd").unwrap();
        std::fs::write(&path,encoded.into_inner()).unwrap();
        let expected=workspace.image.layers.clone();
        let doc=open_image(&path,MAX_IMAGE_SIDE).unwrap();
        assert_eq!(doc.layers.len(),2);
        assert!(doc.restriction.is_none());
        let (tx,rx)=mpsc::channel();
        tx.send(Ok(doc)).unwrap();
        let mut reopened=Workspace::default();
        reopened.open=true;
        reopened.loading=Some(rx);
        frame(&ctx,&mut reopened,&path,vec![]);
        assert!(reopened.loaded_image,"{}",reopened.image.message);
        for (a,b) in reopened.image.layers.iter().zip(&expected) {
            assert_eq!(a.name,b.name);
            assert_eq!(a.visible,b.visible);
            assert_eq!(a.settings.opacity,b.settings.opacity);
            assert_eq!(a.tiles,b.tiles);
        }
        assert_eq!(reopened.image.composite(0),both);
        assert!(reopened.image.undo.is_empty());
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn alpha_output_fills_with_the_chosen_color_without_changing_editable_pixels() {
        let pixels = RgbaImage::from_fn(3, 1, |x, _| match x {
            0 => Rgba([0; 4]),
            1 => Rgba([240, 31, 63, 128]),
            _ => Rgba([20, 50, 81, 255]),
        });
        let mut e = Editor::default();
        e.init_image(&pixels);
        let original = e.composite(0);
        assert!(e.image_alpha);
        e.drawing_background = [16, 32, 64, 255];
        e.background_color = [240, 240, 240];
        for alpha in [false, true] {
            e.image_alpha = alpha;
            let mut expected = original.clone();
            if !alpha {
                *expected.get_pixel_mut(0, 0) = Rgba([16, 32, 64, 255]);
                *expected.get_pixel_mut(1, 0) = Rgba([128, 31, 63, 255]);
            }
            for ext in ["png", "psd"] {
                let mut bytes = Cursor::new(Vec::new());
                e.encode_image(&mut bytes, ext).unwrap();
                let data = bytes.into_inner();
                let decoded = if ext == "png" {
                    assert_eq!(data[25], if alpha { 6 } else { 2 });
                    image::load_from_memory(&data).unwrap().to_rgba8()
                } else {
                    assert_eq!(data[13], 4);
                    psd::decode(&data, (3, 1)).unwrap().0[0].tiles[0].clone()
                };
                assert_eq!(&decoded, if ext == "psd" { &original } else { &expected });
            }
        }
        assert_eq!(e.pixels, pixels);
        assert!(!e.changed && e.undo.is_empty());
    }

    #[test]
    fn both_layered_and_composite_psd_ignore_the_flat_image_alpha_setting() {
        let mut e = Editor::default();
        e.init_image(&RgbaImage::new(2, 1));
        let mut top = e.layers[0].clone();
        top.tiles[0].put_pixel(1, 0, Rgba([190, 51, 82, 107]));
        e.layers.push(top);
        e.background_color = [250, 250, 0];
        for composite_only in [false, true] {
            if composite_only {
                let mut adjustment = e.layers[0].clone();
                adjustment.settings.adjustment = Some(Default::default());
                e.layers.push(adjustment);
            }
            let mut encoded = Vec::new();
            for alpha in [true, false] {
                e.image_alpha = alpha;
                assert_eq!(psd::needs_merged(&e), composite_only);
                let mut out = Cursor::new(Vec::new());
                e.encode_image(&mut out, "psd").unwrap();
                let bytes = out.into_inner();
                let (layers, _, _, _) = psd::decode(&bytes, (2, 1)).unwrap();
                assert_eq!(layers.len(), if composite_only { 1 } else { 2 });
                let merged = super::super::super::psd::decode(Cursor::new(&bytes)).unwrap();
                assert_eq!(merged.get_pixel(0, 0)[3], 0);
                assert_eq!(merged.get_pixel(1, 0)[3], 107);
                encoded.push(bytes);
            }
            assert_eq!(encoded[0], encoded[1]);
        }
    }
    #[test]
    fn image_uses_odd_dimensions_and_has_independent_tile_history() {
        let mut w = Workspace::default();
        w.image
            .init_image(&RgbaImage::from_pixel(5, 3, Rgba([1, 2, 3, 255])));
        assert_eq!(w.image.finite_plane_hit(-2, -1, false), Some((0, 0, 0)));
        assert_eq!(w.image.finite_plane_hit(2, 1, false), Some((0, 4, 2)));
        assert_eq!(w.image.finite_plane_hit(3, 1, false), None);
        w.image.record_layer_change();
        w.image.pixels.put_pixel(0, 0, Rgba([7, 8, 9, 255]));
        assert!(w.image.changed && !w.tile.changed && w.tile.undo.is_empty());
        assert!(!w.image.layers[0].material && !w.image.wrap);
        w.image.history(false);
        assert_eq!(w.image.pixels.get_pixel(0, 0).0, [1, 2, 3, 255]);
    }

    #[test]
    fn failed_encode_or_external_edit_preserves_destination() {
        let dir = std::env::temp_dir().join(format!(
            "uy-image-conflict-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("layer.png");
        std::fs::write(&path, b"first").unwrap();
        let version = FileVersion::read(&path).unwrap();
        std::fs::write(&path, b"other").unwrap();
        assert!(
            write_image(&path, Some(&version), |w| w
                .write_all(b"changed")
                .map_err(|e| e.to_string()))
            .is_err()
        );
        assert!(write_image(&path, None, |_| Err("encode".into())).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"other");
        let next = FileVersion::read(&path).unwrap();
        write_image(&path, Some(&next), |w| {
            w.write_all(b"saved").map_err(|e| e.to_string())
        })
        .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"saved");
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
