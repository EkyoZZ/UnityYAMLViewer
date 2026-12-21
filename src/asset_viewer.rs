//! Text and image reference tabs, with nine-slice editing and in-place replacement.
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{Arc, mpsc}};
use eframe::egui::{self, Color32};
use egui::emath::GuiRounding as _;
use crate::render_system::image_preview::CanvasTexture;
pub(crate) mod nine_slice;
mod seamless;
mod graphic_editor;
mod sequence;
mod alpha_bleed;
mod image_history;
pub(crate) mod image_info;
mod image_dpi;
mod image_browser;
pub(crate) mod psd;
pub(crate) mod watermark;
// Re-enable only when watermark improvements or testing are requested.
const WATERMARK_ENTRY_ENABLED:bool=false;
pub fn set_image_undo_limit(limit:usize){image_history::set_limit(limit);}
mod sequence_tpsheet;
mod svg_preview;
pub(crate) mod pdf_preview;
mod office_preview;
mod spreadsheet_preview;
mod markdown;
mod rtf_preview;
pub fn is_spreadsheet(path:&Path)->bool{spreadsheet_preview::supports(path)}
pub fn is_office_document(path:&Path)->bool{is_paged_document(path)||is_spreadsheet(path)||extension(path)=="rtf"}
pub fn is_office(path: &Path) -> bool { office_preview::supports(path) }
pub fn is_paged_document(path: &Path) -> bool { is_pdf(path) || (is_office(path)&&!is_spreadsheet(path)&&extension(path)!="rtf") }
pub fn is_pdf(path: &Path) -> bool { extension(path) == "pdf" }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct TextReading { size:f32, line:f32, paragraph:f32 }
impl Default for TextReading { fn default()->Self {Self{size:16.0,line:1.3,paragraph:0.0}} }
impl TextReading {
    fn load()->Self {
        let mut value=crate::last_open_dir_config_path().and_then(|p|std::fs::read(p.with_file_name("text_reading.json")).ok())
            .and_then(|bytes|serde_json::from_slice::<Self>(&bytes).ok()).unwrap_or_default();
        if !value.size.is_finite(){value.size=16.0;} if !value.line.is_finite(){value.line=1.3;} if !value.paragraph.is_finite(){value.paragraph=0.0;}
        value.size=value.size.clamp(10.0,48.0);value.line=value.line.clamp(1.0,2.5);value.paragraph=value.paragraph.clamp(0.0,32.0);value
    }
    fn save(&self){if let Some(path)=crate::last_open_dir_config_path().map(|p|p.with_file_name("text_reading.json")){
        if let Some(parent)=path.parent(){let _=std::fs::create_dir_all(parent);}
        if let Ok(bytes)=serde_json::to_vec(self){let _=std::fs::write(path,bytes);}
    }}
    fn apply(&self,job:&mut egui::text::LayoutJob){
        let mut sections=Vec::new();
        for section in &job.sections {
            let mut start=section.byte_range.start.0;
            for part in job.text[section.byte_range.start.0..section.byte_range.end.0].split_inclusive('\n') {
                let end=start+part.len();let mut section=section.clone();section.byte_range=start.into()..end.into();
                section.format.font_id.size=self.size;
                section.format.line_height=Some(self.size*self.line+if part.ends_with('\n'){self.paragraph}else{0.0});
                sections.push(section);start=end;
            }
        }
        job.sections=sections;
    }
}

pub(crate) fn reveal_file(path: &Path) -> std::io::Result<()> {
    crate::media_tools::command("explorer.exe").arg("/select,").arg(path).spawn().map(|_| ())
}

/// Shared by tabs, grouped file rows, and preview file headings.
pub(crate) fn file_context_menu(response:&egui::Response,path:&Path){
    if crate::remote_file::is_hls(path) { return; }
    response.context_menu(|ui|{
        crate::theme::menu_no_wrap(ui);
        if ui.add_enabled(path.is_file(),egui::Button::new(crate::localization::tr("打开文件所在目录"))).clicked(){
            let result=reveal_file(path);
            if let Err(error)=result{ui.ctx().data_mut(|data|data.insert_temp(response.id.with("file_location_error"),error.to_string()));}
            else{ui.close();}
        }
        if ui.button(crate::localization::tr("复制文件地址")).clicked(){ui.ctx().copy_text(path.to_string_lossy().into_owned());ui.close();}
        if let Some(error)=ui.ctx().data(|data|data.get_temp::<String>(response.id.with("file_location_error"))){ui.colored_label(ui.visuals().error_fg_color,error);}
    });
}

/// egui's painter blends in gamma space, so asset RGB must be premultiplied there.
/// Color32::from_rgba_unmultiplied instead premultiplies in linear space.
pub(crate) fn preview_color(rgba: [u8; 4]) -> Color32 {
    let [r, g, b, a] = premultiply_rgba(rgba);
    Color32::from_rgba_premultiplied(r, g, b, a)
}

fn premultiply_rgba([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let multiply = |value: u8| ((u16::from(value) * u16::from(a) + 127) / 255) as u8;
    [multiply(r), multiply(g), multiply(b), a]
}

/// Build a display proxy only when the source exceeds the longest-side limit.
fn bounded_preview(image: &image::RgbaImage, limit: u32) -> std::borrow::Cow<'_, image::RgbaImage> {
    let (w, h) = image.dimensions();
    let longest = u64::from(w.max(h));
    if longest <= u64::from(limit) {
        return std::borrow::Cow::Borrowed(image);
    }
    let scaled = |n| ((u64::from(n) * u64::from(limit) + longest / 2) / longest).max(1) as u32;
    std::borrow::Cow::Owned(image::imageops::thumbnail(image, scaled(w), scaled(h)))
}

pub fn is_tile_project(path:&Path)->bool { extension(path)=="uytile" }
pub fn is_atlas_project(path:&Path)->bool { extension(path)=="uyatlas" }
pub fn is_graphics_project(path:&Path)->bool { is_tile_project(path) || is_atlas_project(path) }
pub fn is_bitmap(path: &Path) -> bool {
    matches!(extension(path).as_str(), "png" | "jpg" | "jpeg" | "tga" | "bmp" | "webp")
}
pub fn is_psd(path: &Path) -> bool { extension(path) == "psd" }
pub fn is_psb(path:&Path)->bool {extension(path)=="psb"}
pub fn is_browsable_image(path: &Path) -> bool { is_bitmap(path) || is_psd(path) || is_psb(path) || extension(path) == "ico" }
pub fn is_image(path: &Path) -> bool { is_browsable_image(path) || extension(path) == "svg" }

fn load_preview_pixels(path: &Path) -> Result<image::RgbaImage, String> {
    if is_psb(path){return psd::load_bounded(path,4096,4096).map_err(|error|format!("{}: {error}",crate::localization::tr("PSB 预览失败")));}
    if is_psd(path) {
        return psd::load(path).map_err(|error| format!("{}: {error}", crate::localization::tr("PSD 预览失败")));
    }
    let mut reader = image::ImageReader::open(path).map_err(|error| error.to_string())?
        .with_guessed_format().map_err(|error| error.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    Ok(reader.decode().map_err(|error| error.to_string())?.to_rgba8())
}

#[cfg(test)]
mod tests {
    #[test]
    fn kept_music_survives_tab_switch_and_transfers_between_tabs(){
        let mut assets=Assets::default();
        let a=PathBuf::from("a.mp3");
        let b=PathBuf::from("b.mp3");
        assert!(assets.kept_music().is_none());
        for path in [&a,&b]{
            assets.media.insert(path.clone(),crate::media_preview::Preview::for_network(None,false,None));
            assets.set_keep_music(path,true);
            assets.pause_media();
            assert!(assets.media[path].playback_starting());
        }
        assert!(!assets.media[&a].playback_starting());
        assets.set_keep_music(&a,false);
        assert_eq!(assets.kept_music(),Some(&b));
        assets.forget(&b);
        assert!(assets.kept_music().is_none());
        assert!(!assets.media.contains_key(&b));
    }
    #[test]
    fn tab_switch_keeps_every_detached_player_running(){
        let mut assets=super::Assets::default();
        let a=std::path::PathBuf::from("a.mp4");let b=std::path::PathBuf::from("b.mp4");let c=std::path::PathBuf::from("c.mp4");
        for path in [&a,&b,&c]{assets.media.insert(path.clone(),crate::media_preview::Preview::for_network(None,false,None));}
        assets.floating_media=vec![a.clone(),b.clone()];assets.pause_media();
        assert!(assets.media[&a].playback_starting());assert!(assets.media[&b].playback_starting());assert!(!assets.media[&c].playback_starting());
    }

    use super::*;
    #[test]
    fn channel_views_keep_color_under_zero_alpha() {
        let pixel = [123, 45, 67, 0];
        assert_eq!(Channel::R.pixel(pixel), [123,123,123,255]);
        assert_eq!(Channel::G.pixel(pixel), [45,45,45,255]);
        assert_eq!(Channel::B.pixel(pixel), [67,67,67,255]);
        assert_eq!(Channel::A.pixel(pixel), [0,0,0,255]);
        assert_eq!(Channel::Rgb.pixel(pixel), [123,45,67,255]);
        assert_eq!(Channel::Rgba.pixel(pixel), pixel);
        assert_eq!(Channel::A.pixel([1,2,3,255]), [255,255,255,255]);
    }
    #[test]
    fn optional_alpha_only_affects_single_color_channels(){
        assert_eq!(Channel::B.preview_pixel([20,40,200,128],true),[100,100,100,255]);
        assert_eq!(Channel::B.preview_pixel([20,40,200,0],false),[200,200,200,255]);
        assert_eq!(Channel::B.preview_pixel([20,40,200,0],true),[0,0,0,255]);
        for channel in [Channel::A,Channel::Rgb,Channel::Rgba] {assert_eq!(channel.preview_pixel([20,40,200,128],true),channel.pixel([20,40,200,128]));}
    }
    #[test]
    fn reference_types_and_syntaxes_include_common_scripts() {
        for extension in ["cs", "lua", "py"] {
            assert!(is_text(Path::new(&format!("example.{extension}"))));
        }
        assert!(is_image(Path::new("texture.JPG")));
        assert!(is_image(Path::new("vector.SVG")));
        assert!(!is_text(Path::new("program.exe")));
    }
    #[test]
    fn photoshop_and_ico_are_browsable_but_not_editable_bitmaps() {
        for extension in ["PSD", "PSB", "ico"] {
            let path = PathBuf::from(format!("example.{extension}"));
            assert!(is_image(&path));
            assert!(is_browsable_image(&path));
            assert!(!is_bitmap(&path));
        }
        assert!(!is_browsable_image(Path::new("example.svg")));
        assert!(!is_browsable_image(Path::new("example.gif")));
        assert!(is_psb(Path::new("large.PSB")));assert!(!is_psd(Path::new("large.PSB")));
    }
}
pub fn is_text(path: &Path) -> bool {
    matches!(extension(path).as_str(), "cs" | "txt" | "md" | "uybk" | "json" | "xml" | "shader" | "hlsl" | "cginc" | "compute" | "glsl" | "uxml" | "uss" | "asmdef" | "asmref" | "meta" | "csv" | "tsv" | "psv" | "log" | "ini" | "toml" | "js" | "ts" | "lua" | "py" | "pyw" | "c" | "cpp" | "h" | "hpp" | "rs" | "java" | "html" | "css" | "sh" | "ps1" | "bat" | "cmd")
}
fn extension(path: &Path) -> String { path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase() }

fn syntax_language(path: &Path) -> String {
    if path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.to_ascii_lowercase().ends_with(".lua.txt")) {
        "lua".into()
    } else if extension(path) == "uybk" { "json".into() } else { extension(path) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Channel { R, G, B, A, Rgb, #[default] Rgba }
impl Channel {
    fn label(self) -> &'static str { match self { Self::R=>"R",Self::G=>"G",Self::B=>"B",Self::A=>"A",Self::Rgb=>"RGB",Self::Rgba=>"RGBA" } }
    fn preview_pixel(self,pixel:[u8;4],apply_alpha:bool)->[u8;4] {
        let mut output=self.pixel(pixel);
        if apply_alpha&&matches!(self,Self::R|Self::G|Self::B) {
            let value=((output[0] as u16*pixel[3] as u16+127)/255) as u8;
            output=[value,value,value,255];
        }
        output
    }
    fn image(self, source: &image::RgbaImage, apply_alpha: bool) -> egui::ColorImage {
        egui::ColorImage::new([source.width() as usize, source.height() as usize], source.pixels().map(|p| preview_color(self.preview_pixel(p.0, apply_alpha))).collect())
    }
    fn pixel(self, pixel: [u8; 4]) -> [u8; 4] {
        let [r,g,b,a] = pixel;
        match self {
            Self::R => [r,r,r,255], Self::G => [g,g,g,255],
            Self::B => [b,b,b,255], Self::A => [a,a,a,255],
            Self::Rgb => [r,g,b,255], Self::Rgba => pixel,
        }
    }
}
type Loaded = Result<(Arc<image::RgbaImage>, egui::ColorImage), String>;
#[derive(Clone, Default, Debug, PartialEq, Eq)]
enum ImageBackground { #[default] Checkerboard, Unity, Custom }
impl ImageBackground {
    fn controls(&mut self, ui: &mut egui::Ui, color:&mut Option<[u8;3]>) {
        let mut mode=match self {Self::Checkerboard=>"",Self::Unity=>"gray",Self::Custom=>"custom"}.to_owned();
        let mut rgb=color.unwrap_or([0;3]);
        crate::theme::shared_preview_background(ui,&mut mode,&mut rgb);
        *self=match mode.as_str() {"gray"=>Self::Unity,"custom"=>Self::Custom,_=>Self::Checkerboard};
        *color=Some(rgb);
    }
}
// Image zoom is measured in physical screen pixels per source pixel, not UI points.
fn image_display_rect(center:egui::Pos2,pixels:egui::Vec2,zoom:f32,ppp:f32)->egui::Rect {
    let ppp=ppp.max(0.01);
    let rect=egui::Rect::from_center_size(center,pixels*(zoom/ppp));
    rect.translate(rect.min.round_to_pixels(ppp)-rect.min)
}

#[derive(Default)]
struct ImageCanvas {
    background: ImageBackground,
    background_color: Option<[u8;3]>,
    zoom: Option<f32>,
    pan: egui::Vec2,
}

impl ImageCanvas {
    fn reset(&mut self, fit: bool) {
        self.zoom = (!fit).then_some(1.0);
        self.pan = egui::Vec2::ZERO;
    }

    fn controls(&mut self, ui: &mut egui::Ui, channel: &mut Channel, apply_alpha: &mut bool, fit: &mut bool, channels_enabled: bool) -> bool {
        ui.add_enabled_ui(channels_enabled, |ui| {
            let mut selected = channel.label().to_owned();
            crate::theme::compact_selector(ui, &mut selected, [("R","R"),("G","G"),("B","B"),("A","A"),("RGB","RGB"),("RGBA","RGBA")]);
            *channel = match selected.as_str() { "R"=>Channel::R,"G"=>Channel::G,"B"=>Channel::B,"A"=>Channel::A,"RGB"=>Channel::Rgb,_=>Channel::Rgba };
            if matches!(channel, Channel::R | Channel::G | Channel::B) {
                crate::theme::compact_toggle_switch(ui, crate::localization::tr("应用 Alpha"), apply_alpha);
            }
        });
        let reset = crate::theme::image_scale_selector(ui, fit);
        self.background.controls(ui,&mut self.background_color);
        reset
    }

    fn show(&mut self, ui: &mut egui::Ui, available: egui::Vec2, texture: &CanvasTexture, channel: Channel,
        position: Option<(usize, usize)>, overlay: impl FnOnce(&egui::Painter, egui::Rect),
    ) -> (egui::Rect, egui::Response, f32) {
        let size = texture.size_vec2();
        let (canvas, response) = ui.allocate_exact_size(available.max(egui::vec2(1.0,1.0)), egui::Sense::drag());
        let pixels_per_point=ui.ctx().pixels_per_point();
        let mut zoom = self.zoom.unwrap_or_else(|| {
            (((canvas.width() - 16.0).max(1.0) / size.x).min((canvas.height() - 16.0).max(1.0) / size.y)*pixels_per_point).clamp(0.01,64.0)
        });
        if response.dragged() { self.pan += ui.input(|input| input.pointer.delta()); }
        if response.hovered() {
            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let next = (zoom * (scroll * 0.002).exp()).clamp(0.01,64.0);
                if let Some(pointer) = response.hover_pos() {
                    let relative = pointer - canvas.center();
                    self.pan = relative - (relative - self.pan) * (next / zoom);
                }
                zoom = next;
                self.zoom = Some(zoom);
                ui.ctx().request_repaint();
            }
        }
        let painter = ui.painter().with_clip_rect(canvas.intersect(ui.clip_rect()));
        let rect = image_display_rect(canvas.center()+self.pan,size,zoom,pixels_per_point);
        let visible = rect.intersect(canvas).intersect(ui.clip_rect());
        if visible.is_positive() {
            if self.background==ImageBackground::Checkerboard {
                // At high zoom, one background square covers exactly one source pixel.
                let aligned = zoom >= 8.0;
                let cell = if aligned { zoom/pixels_per_point } else { 12.0 };
                let origin = if aligned { rect.min } else { visible.min };
                let first = ((visible.min - origin) / cell).floor();
                let last = ((visible.max - origin) / cell).ceil();
                let mut background = egui::Mesh::default();
                for y in first.y as i32..last.y as i32 {
                    for x in first.x as i32..last.x as i32 {
                        let tile = egui::Rect::from_min_size(origin + egui::vec2(x as f32 * cell, y as f32 * cell), egui::vec2(cell,cell)).intersect(visible);
                        let tile = egui::Rect::from_min_max(
                            tile.min.round_to_pixels(painter.pixels_per_point()),
                            tile.max.round_to_pixels(painter.pixels_per_point())).intersect(visible);
                        // Rounding a clipped tile must never expose background outside the image.
                        if !tile.is_positive() {continue;}
                        background.add_colored_rect(tile, Color32::from_gray(if (x+y)%2==0 { 190 } else { 230 }));
                    }
                }
                painter.add(egui::Shape::mesh(background));
            } else {
                let color=if self.background==ImageBackground::Unity {crate::theme::UNITY_PREVIEW_BACKGROUND}else{self.background_color.unwrap_or([0;3])};
                let mut background=egui::Mesh::default();
                background.add_colored_rect(visible,Color32::from_rgb(color[0],color[1],color[2]));
                painter.add(egui::Shape::mesh(background));
            }
            texture.paint(&painter, rect);
            overlay(&painter, rect);
        }
        let info = format!("{} × {} · {} {:.0}%", size.x as usize, size.y as usize, channel.label(), zoom * 100.0);
        let info = match position { Some((index,total)) => format!("{index}/{total} · {info}"), None => info };
        let galley = painter.layout_no_wrap(info, egui::FontId::proportional(13.0), Color32::WHITE);
        let badge_size = galley.size() + egui::vec2(24.0,12.0);
        let badge = egui::Rect::from_center_size(egui::pos2(canvas.center().x, canvas.bottom() - 8.0 - badge_size.y * 0.5), badge_size);
        painter.rect_filled(badge, 6.0, Color32::from_black_alpha(128));
        painter.galley(badge.min + egui::vec2(12.0,6.0), galley, Color32::WHITE);
        if let Some(value) = crate::theme::zoom_preset_menu_with_fit(
            ui, badge, zoom, badge.right() - 12.0, Some(self.zoom.is_none()),
        ) {
            self.zoom = value;
            self.pan = egui::Vec2::ZERO;
        }
        (badge, response, zoom)
    }
}

#[derive(Default)]
struct ImageTab {
    zoom_initialized: bool,
    info:image_info::State,
    editor: nine_slice::Editor,
    seamless: seamless::Editor,
    graphic_editor: graphic_editor::bitmap_workspace::Workspace,
    sequence: sequence::Editor,
    watermark:watermark::Editor,
    original: Option<Arc<image::RgbaImage>>,
    pending: Option<mpsc::Receiver<Loaded>>,
    texture: Option<CanvasTexture>,
    channel: Channel,
    apply_alpha: bool,
    canvas: ImageCanvas,
    error: Option<String>,
}
impl ImageTab {
    fn sync_preview(&mut self, channel: Channel, apply_alpha: bool, path: &Path, ctx: &egui::Context) {
        if self.channel == channel && self.apply_alpha == apply_alpha { return; }
        self.channel = channel;
        self.apply_alpha = apply_alpha;
        if self.pending.is_some() || self.texture.is_some() || self.original.is_some() {
            self.load(path.to_owned(), ctx.clone());
        }
    }
    fn reset_scale(&mut self, fit: bool) {
        self.canvas.reset(fit);
        self.zoom_initialized = true;
    }

    fn load(&mut self, path: PathBuf, ctx: egui::Context) {
        let original = self.original.clone();
        let channel = self.channel;
        let apply_alpha=self.apply_alpha;
        let (send, receive) = mpsc::channel();
        self.pending = Some(receive);
        self.error = None;
        self.texture = None;
        std::thread::spawn(move || {
            let result = (|| {
                let original = if let Some(original) = original { original } else {
                    Arc::new(load_preview_pixels(&path)?)
                };
                let display = channel.image(&original, apply_alpha);
                Ok((original, display))
            })();
            let _ = send.send(result);
            ctx.request_repaint();
        });
    }
}
type NetworkPlayback = (PathBuf, Option<(crate::network_video::Input, Option<crate::network_video::Input>)>);

struct NetworkTab {
    source: crate::network_video::Source,
    tvbox_service: Option<crate::tvbox::ServiceLease>,
    tvbox_player:Option<std::sync::Arc<std::sync::Mutex<crate::tvbox::EpisodePlayer>>>,
    tvbox_reset:bool,
    active: Option<NetworkPlayback>,
    active_selection: Option<String>,
    promoting_cache: bool,
}

#[derive(Default)]
pub struct Assets {
    atlas_projects: sequence::project::Workspace,
    tile_editor: graphic_editor::Editor,
    tile_projects: HashMap<PathBuf,graphic_editor::project_preview::ProjectPreview>,
    rtf:rtf_preview::Preview,
    markdown: markdown::Preview,
    command_markdown: markdown::Preview,
    session_image_fit: bool,
    session_image_channel: Channel,
    session_image_apply_alpha: bool,
    selected_image: Option<PathBuf>,
    displayed_image: Option<PathBuf>,
    image_prefetch: Option<(PathBuf, mpsc::Receiver<Loaded>)>,
    prefetch_skipped: HashSet<PathBuf>,
    browser: image_browser::Browser,
    table: crate::delimited_table::Preview,
    playlists: crate::playlist::Lists,
    tvbox: crate::tvbox::Projects,
    reading: crate::reading::Projects,
    material_graphs: HashMap<PathBuf, crate::material_graph::Preview>,
    media: HashMap<PathBuf, crate::media_preview::Preview>,
    kept_music: Option<PathBuf>,
    floating_media: Vec<PathBuf>,
    network_sources: HashMap<PathBuf, NetworkTab>,
    network_downloads: HashMap<(PathBuf, String), crate::remote_file::Download>,
    network_errors: HashMap<(PathBuf, String), String>,
    models: HashMap<PathBuf, crate::model_preview::Preview>,
    model_painting: HashMap<PathBuf, (PathBuf, graphic_editor::bitmap_workspace::Workspace)>,
    images: HashMap<PathBuf, ImageTab>,
    pdfs: HashMap<PathBuf, pdf_preview::Preview>,
    spreadsheets:HashMap<PathBuf,spreadsheet_preview::Preview>,
    svgs: HashMap<PathBuf, svg_preview::Preview>,
    spine: HashMap<PathBuf, Result<crate::spine_preview::Preview,String>>,

}
impl Assets {
    pub fn new_atlas(&mut self, ctx:&egui::Context) { self.atlas_projects.new_atlas(ctx); }
    pub fn take_saved_atlas(&mut self, ctx:&egui::Context) -> Option<PathBuf> {
        let path=ctx.data_mut(|d|d.remove_temp::<PathBuf>(egui::Id::new("saved_atlas_project")))?;
        self.atlas_projects.forget(&path);
        Some(path)
    }
    pub(crate) fn drop_model_file(&mut self, model: &Path, point: egui::Pos2, file: &Path, batch: bool) -> bool {
        self.models.get_mut(model).is_some_and(|preview| preview.drop_file(point, file, batch))
    }
    pub fn open_pixel_tile(&mut self,ctx:&egui::Context) {
        self.tile_editor.open=true;
        crate::native_window::wake(ctx,egui::Id::new(("pixel_tile",Path::new(""))));
    }
    /// Additional browsing frames have a 64 MiB estimated CPU/GPU budget.
    /// The active frame, fallback frame and independent editors are not cache entries.
    fn update_image_cache(&mut self,ctx:&egui::Context,path:&Path) {
        const BUDGET:usize=64*1024*1024;
        let nearby=if is_browsable_image(path){self.browser.nearby(path)}else{Vec::new()};
        self.prefetch_skipped.retain(|cached|nearby.contains(cached));
        if self.image_prefetch.as_ref().is_some_and(|(loading,_)|loading==path) {
            let (_,receiver)=self.image_prefetch.take().unwrap();
            let tab=self.images.entry(path.to_owned()).or_default();
            if tab.pending.is_none()&&tab.texture.is_none() {tab.pending=Some(receiver);}
        }
        let completed=self.image_prefetch.as_ref().and_then(|(_,receiver)|match receiver.try_recv(){
            Ok(result)=>Some(result),
            Err(mpsc::TryRecvError::Disconnected)=>Some(Err(String::new())),
            Err(mpsc::TryRecvError::Empty)=>None,
        });
        if let Some(result)=completed {
            let (loaded,_)=self.image_prefetch.take().unwrap();
            if nearby.contains(&loaded) {
                match result {
                    Ok((original,display))=>{
                        let tab=self.images.entry(loaded.clone()).or_default();
                        // A foreground reload/editor owns its own result.
                        if tab.original.is_none()&&tab.pending.is_none()&&tab.texture.is_none(){
                            tab.original=Some(original);
                            tab.texture=Some(CanvasTexture::new(display));
                        }
                    },
                    Err(_)=>{self.prefetch_skipped.insert(loaded);},
                }
            }
        }
        let mut remaining=BUDGET;
        let mut keep=HashSet::new();
        for cached in &nearby {
            if Some(cached)==self.displayed_image.as_ref(){continue;}
            if let Some(tab)=self.images.get(cached) {
                let bytes=tab.original.as_ref().map_or(0,|image|image.as_raw().len().saturating_mul(4));
                if bytes>0&&bytes<=remaining {remaining-=bytes;keep.insert(cached.clone());}
            }
        }
        for (other,tab) in &mut self.images {
            if other!=path&&Some(other)!=self.displayed_image.as_ref()&&!keep.contains(other)
                &&!tab.editor.open&&!tab.editor.busy()&&!tab.seamless.active()&&!tab.sequence.active()&&!tab.watermark.active() {
                tab.original=None;tab.texture=None;tab.pending=None;tab.editor.release();
            }
        }
        // Keep one speculative decoder alive even when navigation outruns it.
        // Do not spawn a fresh worker for every skipped frame.
        if self.image_prefetch.is_some()||remaining<16||!self.images.get(path).is_some_and(|tab|tab.texture.is_some()&&tab.pending.is_none()) {return;}
        let next=nearby.into_iter().find(|candidate|is_bitmap(candidate)&&!self.prefetch_skipped.contains(candidate)
            &&!self.images.get(candidate).is_some_and(|tab|tab.texture.is_some()||tab.pending.is_some()||tab.error.is_some()));
        let Some(next)=next else{return;};
        let channel = self.session_image_channel;
        let apply_alpha = self.session_image_apply_alpha;
        let tab = self.images.entry(next.clone()).or_default();
        tab.channel = channel;
        tab.apply_alpha = apply_alpha;
        let (send,receive)=mpsc::channel();
        self.image_prefetch=Some((next.clone(),receive));
        let ctx=ctx.clone();
        std::thread::spawn(move||{
            let result=(||{
                // Read dimensions on this worker before allocating full pixels.
                let (width,height)=image::ImageReader::open(&next).map_err(|e|e.to_string())?
                    .with_guessed_format().map_err(|e|e.to_string())?.into_dimensions().map_err(|e|e.to_string())?;
                if u64::from(width)*u64::from(height)*16>remaining as u64{return Err(String::new());}
                let original=Arc::new(load_preview_pixels(&next)?);
                let pixels=original.pixels().map(|pixel|preview_color(channel.preview_pixel(pixel.0,apply_alpha))).collect();
                let display=egui::ColorImage::new([original.width() as usize,original.height() as usize], pixels);
                Ok((original,display))
            })();
            let _=send.send(result);ctx.request_repaint();
        });
    }
    pub(crate) fn show_command_reference(&mut self, ui: &mut egui::Ui) {
        const REFERENCES: [&str; 7] = [
            include_str!("../docs/command-help/zh-CN.md"),
            include_str!("../docs/command-help/zh-TW.md"),
            include_str!("../docs/command-help/en.md"),
            include_str!("../docs/command-help/ja.md"),
            include_str!("../docs/command-help/ko.md"),
            include_str!("../docs/command-help/de.md"),
            include_str!("../docs/command-help/fr.md"),
        ];
        let language = crate::localization::language_index();
        let document = Path::new(crate::localization::LANGUAGES[language].0);
        ui.push_id(("command_reference", language), |ui| {
            self.command_markdown.show(ui, document, REFERENCES[language], &TextReading::default());
        });
    }

    pub fn set_default_image_fit(&mut self, enabled: bool) { self.session_image_fit = enabled; }
    // A newly selected image may still be loading while the previous texture is on screen.
    pub(crate) fn select_image_preview(&mut self, path: Option<&Path>) {
        if self.selected_image.as_deref() == path { return; }
        self.selected_image = path.map(Path::to_owned);
        if self.browser.is_multiple() {
            if let Some(tab) = path.and_then(|path| self.images.get_mut(path)) {
                tab.reset_scale(self.session_image_fit);
            }
        }
    }
    pub fn select_folder_image(&mut self, path: &Path) {
        if is_browsable_image(path) { self.browser.select_from_folder(path); }
    }
    pub fn set_default_image_browse(&mut self,enabled:bool){self.browser.set_default_multiple(enabled);}
    pub fn show_pdf_fullscreen(&mut self,ui:&mut egui::Ui,path:&Path){self.pdfs.entry(path.to_owned()).or_default().show(ui,path);}
    pub fn retry_pdf_components(&mut self){for preview in self.pdfs.values_mut(){preview.retry_component();}}
    pub fn request_media_playback(&mut self, path: &Path) {
        self.playlists.request(path);
        if let Some(preview) = self.media.get_mut(path) { preview.request_playback(); }
    }
    pub fn stream_title(&self, path: &Path) -> Option<&str> {
        self.media.get(path)?.stream_title()
    }
    pub fn retry_media_decoder(&mut self,path:&Path) {
        self.playlists.retry(path);
        if let Some(preview)=self.media.get_mut(path){preview.retry_missing_decoder();}
    }
    pub fn media_fullscreen(&mut self,ctx:&egui::Context,path:Option<&Path>)->bool {
        if path.is_some_and(|path|crate::media_preview::floating::contains(ctx,path)) {
            if ctx.input_mut(|input|input.consume_key(egui::Modifiers::NONE,egui::Key::F11)) {
                crate::media_preview::floating::fullscreen_window(ctx,path.unwrap());
            }
            return false;
        }
        let video=path.is_some_and(|path|self.playlists.has_video(path)||self.media.get(path).is_some_and(|preview|preview.has_video()));
        let fullscreen=crate::media_preview::is_fullscreen(ctx);
        let owner_id=egui::Id::new("media_fullscreen_path");
        let owner=ctx.data(|data|data.get_temp::<PathBuf>(owner_id));
        let changed=fullscreen && owner.as_deref().is_some_and(|owner|Some(owner)!=path);
        let toggle=video && ctx.input_mut(|input|input.consume_key(egui::Modifiers::NONE,egui::Key::F11));
        let escape=fullscreen && ctx.input_mut(|input|input.consume_key(egui::Modifiers::NONE,egui::Key::Escape));
        if toggle || escape || changed || (fullscreen && !video && !path.and_then(|path| self.media.get(path)).is_some_and(|preview| preview.playback_starting())) {crate::media_preview::set_fullscreen(ctx,video && !fullscreen && !escape && !changed);}
        let fullscreen=crate::media_preview::is_fullscreen(ctx);
        ctx.data_mut(|data|{if fullscreen {if let Some(path)=path{data.insert_temp(owner_id,path.to_owned());}}else{data.remove::<PathBuf>(owner_id);}});
        fullscreen
    }
    pub fn show_media_fullscreen(&mut self,ui:&mut egui::Ui,path:&Path) {
        crate::media_preview::floating::set_source(ui.ctx(),path);
        if self.has_network_source(path) { self.show_network(ui, path, true); return; }
        if crate::playlist::is_playlist(path){let mut keep=self.kept_music.as_deref()==Some(path);
            self.playlists.show(ui,path,true,&mut keep);
            self.set_keep_music(path,keep);
            return;}
        if let Some(preview)=self.media.get_mut(path){preview.show(ui,path);}
    }
    pub fn invalidate_playlist(&mut self,path:&Path){self.playlists.invalidate(path);}
    pub fn playlist_error(&self,path:&Path)->Option<&str>{self.playlists.error(path)}
    pub fn playlist_dirty(&self,path:&Path)->bool{self.playlists.dirty(path)}
    pub fn playlist_dirty_paths(&self)->Vec<PathBuf>{self.playlists.dirty_paths()}
    pub fn request_rtf_editor_close(&self) -> bool { self.rtf.request_editor_close() }
    pub fn update_rtf_editor_theme(&self, ctx: &egui::Context) { self.rtf.update_editor_theme(ctx); }
    pub fn resolve_playlist_dirty(&mut self,path:&Path,save:bool)->bool{self.playlists.resolve_dirty(path,save)}
    pub fn playlist_in_use(&self)->Vec<PathBuf>{self.playlists.in_use()}
    pub(crate) fn kept_music(&self)->Option<&PathBuf>{self.kept_music.as_ref()}

    fn music_preview(&self,path:&Path)->Option<&crate::media_preview::Preview>{
        self.media.get(path).or_else(||self.playlists.current_preview(path))
    }
    pub(crate) fn music_playing(&self,path:&Path)->bool{
        self.kept_music.as_deref()==Some(path) && self.music_preview(path).is_some_and(|p|p.playlist_playing())
    }
    fn suspend_music(&mut self,path:&Path){
        if let Some(p)=self.media.get_mut(path){p.suspend_tab();}
        if let Some(p)=self.playlists.current_preview_mut(path){p.suspend_tab();}
    }
    fn set_keep_music(&mut self,path:&Path,keep:bool){
        if self.kept_music.as_deref()==Some(path) {
            if !keep {self.kept_music=None;}
        } else if keep {
            if let Some(old)=self.kept_music.replace(path.to_owned()) {
                if !self.floating_media.contains(&old) {
                    self.suspend_music(&old);
                }
            }
        }
    }
    pub(crate) fn tick_music(&mut self,ctx:&egui::Context,active:Option<&Path>,floating:&[PathBuf]){
        let Some(key)=self.kept_music.clone() else{return;};
        if self.music_preview(&key).is_some_and(|p|p.has_video()){
            self.kept_music=None;
            if active!=Some(&key) && !floating.contains(&key){self.suspend_music(&key);}
            return;
        }
        if active==Some(&key) || floating.contains(&key){return;}
        self.background_audio(ctx,&key);
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
    pub fn pause_media(&mut self) {self.pause_media_except(None);}
    pub fn pause_media_except(&mut self,preserve:Option<&Path>) {
        self.reading.pause_narration();
        let mut exempt=self.floating_media.clone();
        exempt.extend(self.kept_music.iter().cloned());
        self.playlists.pause_except(&exempt);
        for (path,tab) in &mut self.media {if preserve!=Some(path.as_path())&&!exempt.contains(path){tab.suspend_tab();}}
    }
    pub fn stop_all_media(&mut self) {self.floating_media.clear();for player in self.media.values_mut(){player.deactivate();}self.playlists.stop_all();}
    pub(crate) fn desktop_lyrics(&mut self,ctx:&egui::Context) {
        use crate::media_preview::desktop_lyrics as bar;
        let Some(key)=bar::owner(ctx) else{return;};
        let title=self.playlists.playback_title(&key)
            .or_else(||self.network_sources.get(&key).map(|tab|{
                let title=&tab.source.title;
                if tab.tvbox_player.is_some(){title.split_once(" · ").map_or(title.as_str(),|(_,track)|track).to_owned()}else{title.clone()}
            }))
            .filter(|s|!s.trim().is_empty())
            .unwrap_or_else(||key.file_stem().unwrap_or_default().to_string_lossy().into_owned());
        let mut transport=bar::Transport::default();
        #[cfg(windows)]
        if bar::settings_open(ctx){
            transport.controls=self.tray_controls(&key);
            transport.path=self.playlists.lyric_track_path(&key)
                .or_else(||self.network_sources.get(&key)?.active.as_ref().map(|(path,_)|path.as_path()))
                .unwrap_or(&key).to_owned();
            transport.tracks=self.playlists.lyric_tracks(&key).or_else(||{
                let player=self.network_sources.get(&key)?.tvbox_player.as_ref()?;
                let tracks=player.lock().unwrap_or_else(|e|e.into_inner()).lyric_tracks();
                transport.controls=Some(crate::tray::Controls {
                    playing:transport.controls.is_some_and(|c|c.playing),
                    previous:tracks.current>0,
                    next:tracks.current+1<tracks.items.len(),
                });
                Some(tracks)
            });
        }
        let preview=if crate::playlist::is_playlist(&key){self.playlists.current_preview_mut(&key)}else{self.media.get_mut(&key)};
        if let Some(p)=preview {
            if p.has_video(){bar::close(ctx);}else{bar::show(ctx,Some(p),&title,&mut transport);}
        } else if self.playlists.contains(&key)||self.network_sources.contains_key(&key){
            bar::show(ctx,None,&title,&mut transport);
        }else{bar::close(ctx);}
        #[cfg(windows)]
        if let Some(action)=transport.action {
            if let Some(player)=self.network_sources.get(&key).and_then(|tab|tab.tvbox_player.clone()){
                let path=self.network_sources.get(&key).and_then(|tab|tab.active.as_ref()).map(|(p,_)|p.clone()).unwrap_or_else(||key.clone());
                player.lock().unwrap_or_else(|e|e.into_inner()).lyric_action(ctx,action,self.media.get_mut(&key),&path);
            }else{self.tray_action(ctx,&key,action);}
        }
        if let Some(tracks)=transport.tracks.filter(|s|s.mode_changed || s.pick.is_some()){
            if crate::playlist::is_playlist(&key){
                self.playlists.apply_lyric_tracks(&key,tracks);
            }else if let Some(player)=self.network_sources.get(&key).and_then(|tab|tab.tvbox_player.as_ref()){
                player.lock().unwrap_or_else(|e|e.into_inner()).apply_lyric_tracks(ctx,tracks);
            }
            ctx.request_repaint();
        }
    }
    pub fn show_floating_media(&mut self,ctx:&egui::Context) {
        for player in self.media.values_mut(){player.expire_inactive(ctx);}
        self.playlists.expire_inactive(ctx);
        self.floating_media=crate::media_preview::floating::owners(ctx);
        for path in self.floating_media.clone() {
            if !self.media.contains_key(&path) && !self.playlists.contains(&path) {
                crate::media_preview::floating::dismiss_path(ctx,&path);
                self.floating_media.retain(|value|value!=&path);
                continue;
            }
            let title=self.playlists.playback_title(&path)
                .or_else(||self.network_sources.get(&path).map(|tab|tab.source.title.clone()))
                .filter(|title|!title.trim().is_empty())
                .unwrap_or_else(||path.file_name().unwrap_or_default().to_string_lossy().into_owned());
            let video_size=self.playlists.native_video_size(&path).or_else(||self.media.get(&path).and_then(crate::media_preview::Preview::native_video_size));
            let audio_only=self.media.get(&path).is_some_and(|preview|preview.is_audio_presentation()) || (self.playlists.contains(&path)&&!self.playlists.has_video(&path));
            // TvBox titles combine the collection and current track. Keep the
            // compact audio window focused on the track without changing tabs.
            let title=if audio_only&&self.network_sources.contains_key(&path){
                title.split_once(" · ").map_or(title.clone(),|(_,track)|track.to_owned())
            }else{title};
            let size=if audio_only{Some(egui::vec2(480.,600.))}else{video_size};
            crate::media_preview::floating::show(ctx,&path,&title,size,audio_only,|ui|self.show_media_fullscreen(ui,&path));
        }
        while let Some(path)=crate::media_preview::floating::take_pause(ctx) {
            if let Some(player)=self.media.get_mut(&path){player.pause_floating();}
            self.playlists.pause_floating(&path);
        }
        while let Some((path,hidden,resume))=crate::media_preview::floating::take_boss_action(ctx){
            if hidden{
                let media=self.media.get_mut(&path).is_some_and(crate::media_preview::Preview::pause_for_boss);
                let playlist=self.playlists.pause_for_boss(&path);crate::media_preview::floating::boss_resume_state(ctx,&path,media||playlist);
            }else if resume{
                if let Some(player)=self.media.get_mut(&path){player.request_playback();}
                self.playlists.request(&path);ctx.request_repaint_of(crate::media_preview::floating::viewport_for(&path));
            }
        }
    }
    pub fn forget(&mut self, path: &Path) { self.set_keep_music(path,false); self.tvbox.forget(path); self.reading.forget(path); self.atlas_projects.forget(path); if !self.tile_projects.get(path).is_some_and(|p|p.active()){self.tile_projects.remove(path);} if extension(path)=="rtf"{self.rtf.invalidate(path);} if extension(path)=="md" {self.markdown.invalidate();} self.prefetch_skipped.remove(path);if self.image_prefetch.as_ref().is_some_and(|(loading,_)|loading==path){self.image_prefetch=None;} self.browser.forget(path); self.material_graphs.remove(path); self.playlists.forget(path); self.media.remove(path);if !self.images.get(path).is_some_and(|t|t.graphic_editor.active()){self.images.remove(path);}if self.displayed_image.as_deref()==Some(path){self.displayed_image=None;} self.spine.remove(path); self.models.remove(path); self.svgs.remove(path); self.pdfs.remove(path);self.spreadsheets.remove(path); }
    pub fn pause_material_graphs(&mut self){for preview in self.material_graphs.values_mut(){preview.deactivate();}}
    pub fn show_material_graph(&mut self,ui:&mut egui::Ui,path:&Path,text:&str){
        for (other,preview) in &mut self.material_graphs {if other!=path{preview.deactivate();}}
        let catalog=ui.ctx().data_mut(|d|d.get_temp::<Arc<HashMap<String,PathBuf>>>(egui::Id::new("asset_catalog")));
        if path.extension().is_some_and(|e|e.eq_ignore_ascii_case("mat"))&&catalog.is_none(){ui.spinner();ui.label(crate::localization::tr("正在索引资源"));return;}
        let preview=self.material_graphs.entry(path.to_owned()).or_insert_with(||crate::material_graph::Preview::new(ui.ctx(),path,text,catalog.unwrap_or_default()));
        let reload=ui.push_id(("material_graph_file",path),|ui|preview.show(ui)).inner;
        if reload{self.material_graphs.remove(path);}
    }
    pub fn open_slice_preview(&mut self,path:&Path,request:nine_slice::processing::Request,ctx:&egui::Context)->bool {
        if !is_bitmap(path) { return false; }
        if self.images.get(path).is_some_and(|t|t.editor.open) {crate::native_window::wake(ctx,egui::Id::new(("nine_slice",path)));return true}
        if self.images.values().filter(|t|t.editor.open||t.editor.busy()).count()>=10 {return false}
        let tab=self.images.entry(path.to_owned()).or_default();tab.channel=Channel::Rgba;
        tab.editor.open_preview(request);if tab.original.is_none()&&tab.pending.is_none(){tab.load(path.to_owned(),ctx.clone());}
        crate::native_window::wake(ctx,egui::Id::new(("nine_slice",path)));true
    }
    pub fn show_slice_previews(&mut self,ctx:&egui::Context) {
        for (texture, workspace) in self.model_painting.values_mut() {
            workspace.show(ctx, texture, None);
        }
        self.atlas_projects.show_editors(ctx);
        for (path,preview) in &mut self.tile_projects {preview.show_editor(ctx,path);}
        self.tile_editor.show(ctx,Path::new(""),None);
        for changed in self.browser.poll_optimization() {
            if let Some(tab) = self.images.get_mut(&changed) {
                tab.info = Default::default();
            }
        }
        self.browser.show_optimization_report(ctx);
        let mut saved_paths=Vec::new();
        for (path,tab) in &mut self.images {
            tab.graphic_editor.show(ctx,path,tab.original.as_deref());
            if let Some(saved)=tab.graphic_editor.take_saved(){saved_paths.push(saved);}
            if let Some(original)=&tab.original {tab.sequence.show(ctx,path,original);}
            tab.watermark.show(ctx,path,tab.original.as_ref());
            if !tab.editor.open&&!tab.editor.busy()&&!tab.seamless.active(){
                if let Some(original)=&tab.original {tab.seamless.show(ctx,path,original);}
                continue
            }
            if let Some(message)=nine_slice::Editor::refresh_message(ctx,path) {tab.original=None;tab.texture=None;tab.pending=None;tab.editor.replaced(message);}
            if tab.original.is_none()&&tab.pending.is_none()&&tab.error.is_none(){tab.load(path.clone(),ctx.clone());}
            if let Some(result)=tab.pending.as_ref().and_then(|r|r.try_recv().ok()) {
                tab.pending=None;
                match result {Ok((original,display))=>{tab.original=Some(original);tab.texture=Some(CanvasTexture::new(display));},Err(error)=>{tab.error=Some(error);tab.editor.open=false;tab.seamless=Default::default();}}
            }
            if let (Some(original),Some(texture))=(&tab.original,&tab.texture) {
                tab.seamless.show(ctx,path,original);
                if tab.editor.show(ctx,path,original,texture){tab.original=None;tab.texture=None;tab.pending=None;}
            }
        }
        for saved in saved_paths {
            if let Some(tab)=self.images.get_mut(&saved) {
                tab.info=Default::default();tab.original=None;tab.texture=None;tab.load(saved.clone(),ctx.clone());
            }
            self.browser.forget(&saved);
        }
    }
    pub fn set_network_source(&mut self, path: PathBuf, source: crate::network_video::Source) {
        self.network_sources.insert(path, NetworkTab { source, tvbox_service:None,tvbox_player:None,tvbox_reset:false, active: None, active_selection: None, promoting_cache: false });
    }
    pub fn retain_tvbox_service(&mut self,path:&Path,lease:Option<crate::tvbox::ServiceLease>){
        if let Some(tab)=self.network_sources.get_mut(path){tab.tvbox_service=lease;}
    }
    pub fn set_tvbox_player(&mut self,path:&Path,player:Option<std::sync::Arc<std::sync::Mutex<crate::tvbox::EpisodePlayer>>>){
        if let Some(tab)=self.network_sources.get_mut(path){tab.tvbox_player=player;tab.tvbox_reset=true;}
    }

    pub fn is_tvbox_source(&self, path: &Path) -> bool {
        self.network_sources.iter().any(|(key, tab)| (tab.tvbox_player.is_some() || tab.tvbox_service.is_some()) && (key == path || tab.source.url == path.to_string_lossy() || tab.source.video.iter().any(|variant| variant.input.as_ref().is_some_and(|input| input.path == path))))
    }
    pub fn has_network_source(&self, path: &Path) -> bool { self.network_sources.contains_key(path) }

    pub fn close_network_source(&mut self, path: &Path) {
        self.network_sources.remove(path);
        self.network_errors.retain(|(key, _), _| key != path);
    }

    pub fn network_files_in_use(&self) -> impl Iterator<Item = PathBuf> + '_ {
        self.network_sources.values().flat_map(|tab| {
            let mut files = Vec::new();
            if let Some((path, inputs)) = &tab.active {
                if path.is_file() { files.push(path.clone()); }
                if let Some(audio) = inputs.as_ref().and_then(|(_, audio)| audio.as_ref()).filter(|audio| audio.local) {
                    files.push(audio.path.clone());
                }
            }
            files
        })
    }

    pub fn show_network(&mut self, ui: &mut egui::Ui, key: &Path, fullscreen: bool) {
        if crate::media_preview::floating::tab_placeholder(ui,key){return;}
        let mut keep=self.kept_music.as_deref()==Some(key);
        self.update_network(&ui.ctx().clone(),Some(ui),key,fullscreen,&mut keep);
        self.set_keep_music(key,keep);
    }

    #[cfg(windows)]
    pub(crate) fn tray_controls(&self,key:&Path)->Option<crate::tray::Controls> {
        if crate::playlist::is_playlist(key){return self.playlists.tray_controls(key);}
        let preview=self.media.get(key)?;
        let list=self.network_sources.get(key).and_then(|tab|tab.tvbox_player.as_ref())
            .is_some_and(|p|p.lock().unwrap_or_else(|e|e.into_inner()).has_song_list());
        preview.tray_controls(list)
    }
    #[cfg(windows)]
    pub(crate) fn tray_action(&mut self,ctx:&egui::Context,key:&Path,action:crate::tray::Action) {
        if crate::playlist::is_playlist(key){self.playlists.tray_action(ctx,key,action);return;}
        let path=self.network_sources.get(key).and_then(|tab|tab.active.as_ref())
            .map_or(key,|(path,_)|path.as_path());
        if let Some(preview)=self.media.get_mut(key){preview.tray_action(ctx,path,action);}
    }
    pub(crate) fn background_audio(&mut self,ctx:&egui::Context,key:&Path) {
        if self.has_network_source(key) {
            if self.media.get(key).is_some_and(|p|!p.has_video()) {
                self.update_network(ctx,None,key,false,&mut false);
            }
        } else if crate::playlist::is_playlist(key) {
            self.playlists.background_audio(ctx,key);
        } else if let Some(preview)=self.media.get_mut(key).filter(|p|p.is_audio_presentation()) {
            preview.background_audio(ctx,key);
        }
    }

    fn update_network(&mut self,ctx:&egui::Context,mut ui:Option<&mut egui::Ui>,key:&Path,fullscreen:bool,keep:&mut bool) {
        use crate::localization::tr;
        let Some(tab) = self.network_sources.get_mut(key) else { return; };
        if let Some(player)=&tab.tvbox_player{
            let mut player=player.lock().unwrap_or_else(|e|e.into_inner());
            self.tvbox.sync_player_site(ctx, &mut player);
            // Keep the active timeline until release so the user's final seek wins over a ready retry.
            if !self.media.get(key).is_some_and(|preview|preview.episode_scrubbing())
                && let Some((source,resume))=player.poll(ctx) {
                ctx.data_mut(|d|{let id=egui::Id::new("tvbox_episode_titles");let mut titles=d.remove_temp::<Vec<(PathBuf,String)>>(id).unwrap_or_default();titles.push((key.to_owned(),source.title.clone()));d.insert_temp(id,titles);});
                if let Some((position,playing))=resume {
                    if let Some(preview)=self.media.get_mut(key){preview.prepare_network_resume(position,playing);}
                }
                tab.source=source;tab.active=None;tab.tvbox_reset=resume.is_none();
                tab.tvbox_service=player.lease();
            }
        }
        if tab.source.url.is_empty(){
            if let Some(player)=&tab.tvbox_player{
                if self.media.get(key).is_none_or(|preview|!preview.is_unresolved_episode()){
                    let preview=crate::media_preview::Preview::for_unresolved_episode(self.media.get(key));self.media.insert(key.to_owned(),preview);
                }
                let preview=self.media.get_mut(key).unwrap();
                let mut player=player.lock().unwrap_or_else(|e|e.into_inner());
                if let Some(ui)=ui {player.render(ui,preview,key,fullscreen);}
                else {player.background_audio(ctx,preview,key);}
            }
            return;
        }
        let source = &mut tab.source;
        // A refreshed episode has active=None: never replace its new URL with old probe variants.
        if tab.active.is_some() && source.is_direct_default() {
            if let Some((video, audio)) = self.media.get(key).and_then(|preview| preview.network_variants()) {
                if !video.is_empty() {
                    let first = source.selected_video;
                    source.video.splice(first..=first, video.iter().cloned());
                    source.audio = audio.clone();
                    source.selected_audio = 0;
                }
            }
        }
        let video_choices = source.video.len() > 1;
        let audio_choices = source.video[source.selected_video].separate_audio && source.audio.len() > 1;
        if !fullscreen && (video_choices || audio_choices) && let Some(ui)=ui.as_deref_mut() {
            ui.horizontal_wrapped(|ui| {
                if video_choices {
                    egui::ComboBox::from_id_salt(("network_video", key)).selected_text(&source.video[source.selected_video].label)
                        .show_ui(ui, |ui| for (index, format) in source.video.iter().enumerate() {
                            ui.selectable_value(&mut source.selected_video, index, &format.label);
                        });
                }
                if audio_choices {
                    egui::ComboBox::from_id_salt(("network_audio", key)).selected_text(&source.audio[source.selected_audio].label)
                        .show_ui(ui, |ui| for (index, audio) in source.audio.iter().enumerate() {
                            ui.selectable_value(&mut source.selected_audio, index, &audio.label);
                        });
                }
            });
        }
        let selection = source.selection();
        let job_key = (key.to_owned(), selection.key());
        let downloaded = selection.downloaded();
        let same_selection = tab.active_selection.as_ref() == Some(&job_key.1);
        #[cfg(windows)]
        if !same_selection && downloaded.is_none() && !self.network_downloads.contains_key(&job_key) {
            selection.migrate_song();
        }
        let fully_cached = selection.fully_cached();
        let playback = if let Some(path) = &downloaded {
            Some((path.clone(), None))
        } else if same_selection && tab.active.is_some() && self.network_downloads.contains_key(&job_key) {
            tab.active.clone()
        } else {
            selection.inputs().map(|inputs| {
                let path = inputs.0.path.clone();
                let needs_tracks = !inputs.0.local || inputs.1.is_some();
                (path, needs_tracks.then_some(inputs))
            })
        };
        let Some((path, inputs)) = playback else {
            self.media.remove(key);
            tab.active = None;
            tab.active_selection = None;
            if let Some(ui)=ui {ui.label(tr("此格式无法在线播放，可在视频提取窗口下载后播放。"));}
            return;
        };
        let discover = source.is_direct_default();
        let identity = (path.clone(), inputs.clone());
        if tab.active.as_ref() != Some(&identity) || !self.media.contains_key(key) {
            tab.promoting_cache = same_selection && fully_cached && tab.active.as_ref().is_some_and(|(_, inputs)| {
                inputs.as_ref().is_some_and(|(video, audio)| !video.local || audio.as_ref().is_some_and(|audio| !audio.local))
            });
            let previous = self.media.get(key);
            let preview = if tab.tvbox_reset {crate::media_preview::Preview::for_network_episode(inputs.clone(),discover,previous)}else{crate::media_preview::Preview::for_network(inputs.clone(), discover, previous)};
            let mut preview=preview;
            if let Some(player)=&tab.tvbox_player {
                let mut player=player.lock().unwrap_or_else(|e|e.into_inner());
                if let Some(position)=player.take_initial_resume(){preview.prepare_network_resume(position,true);}
                if let Some(fraction)=player.take_initial_fraction(){preview.prepare_episode_fraction(fraction);}
            }
            tab.tvbox_reset=false;
            self.media.insert(key.to_owned(), preview);
            tab.active = Some(identity);
        }
        tab.active_selection = Some(job_key.1.clone());
        let preview = self.media.get_mut(key).unwrap();
        if fully_cached && path.with_extension("lrc").is_file(){preview.set_cached_lyrics(&path,ctx);}
        else{preview.set_lyrics(source.lyrics.as_deref(),ctx);}
        let Some(ui)=ui else {
            if let Some(player)=&tab.tvbox_player {
                player.lock().unwrap_or_else(|e|e.into_inner()).background_audio(ctx,preview,&path);
            } else {preview.background_audio(ctx,&path);}
            return;
        };
        crate::media_preview::floating::set_source(ui.ctx(),key);
        if preview.has_media_info() || preview.playlist_failed() { tab.promoting_cache = false; }
        if !fullscreen {
            ui.horizontal_wrapped(|ui| {
                if preview.audio_only_codec().is_some(){
                    ui.label(&source.title);
                    let mut selected="lyrics".to_owned();
                    crate::theme::small_selector(ui,&mut selected,[("lyrics","歌词")]);
                }
                preview.keep_music_switch(ui,keep);
                preview.header_controls(ui, &path);
                let song_list = preview.audio_only_codec().is_some()
                    && tab.tvbox_player.as_ref().is_some_and(|player| {
                        player.lock().unwrap_or_else(|e|e.into_inner()).has_song_list()
                    });
                let batch_running = song_list && tab.tvbox_player.as_ref().is_some_and(|player| {
                    player.lock().unwrap_or_else(|e|e.into_inner()).song_list_running(ui.ctx())
                });
                if let Some(job) = self.network_downloads.get_mut(&job_key) {
                    job.show(ui);
                } else if tab.promoting_cache {
                    ui.add_enabled(false, egui::Button::new(tr("缓存完毕")));
                } else if downloaded.is_some() {
                    if downloaded.is_some() && ui.link(tr("已下载"))
                        .on_hover_text(tr("打开文件所在目录")).clicked() {
                        if let Err(error) = reveal_file(&path) { self.network_errors.insert(job_key.clone(), error.to_string()); }
                    }
                } else if let Some(duration) = preview.playlist_duration().filter(|d| d.is_finite() && *d > 0.0) {
                    let split = selection.separate_pair();
                    let options: &[(bool, &str)] = if split && selection.merged_cache().is_none() {
                        if fully_cached { &[(true, "音视合并缓存")] }
                        else { &[(false, "音视分开缓存"), (true, "音视合并缓存")] }
                    } else if !fully_cached || (source.lyrics.is_some() && !path.with_extension("lrc").is_file()) {
                        if song_list { &[(false, "缓存本曲")] } else { &[(false, "缓存到本地")] }
                    } else { &[] };
                    for &(merge, label) in options {
                        let inputs = selection.inputs();
                        if ui.add_enabled(!batch_running && (!discover || preview.audio_only_codec().is_some() || fully_cached) && inputs.is_some(), egui::Button::new(tr(label))).clicked() {
                            self.network_errors.remove(&job_key);
                            let mut name = format!("{} · {}", source.title, source.video[source.selected_video].label);
                            if split { name.push_str(&format!(" · {}", tr(label))); }
                            self.network_downloads.insert(job_key.clone(), crate::remote_file::Download::start(
                                ui.ctx(), name, source.url.clone(), selection.clone(), inputs.unwrap(), duration,
                                preview.audio_only_codec(), source.lyrics.clone(), merge,
                                if song_list {tab.tvbox_player.as_ref().map(|p|p.lock().unwrap_or_else(|e|e.into_inner()).current_song_path())} else {None}));
                            ui.ctx().request_repaint();
                            break;
                        }
                    }
                }
                if song_list && let Some(player) = &tab.tvbox_player {
                    player.lock().unwrap_or_else(|e|e.into_inner()).song_list_button(
                        ui, source, batch_running || self.network_downloads.contains_key(&job_key));
                    let folder=player.lock().unwrap_or_else(|e|e.into_inner()).song_folder();
                    if folder.is_dir() && ui.link(tr("打开缓存目录")).on_hover_text(folder.display().to_string()).clicked() {
                        if let Err(error)=crate::media_tools::command("explorer.exe").arg(folder).spawn() {
                            self.network_errors.insert(job_key.clone(),error.to_string());
                        }
                    }
                }
                let address = preview.playback_address(&path);
                if ui.link(tr("播放地址")).on_hover_text(&address).clicked() {
                    ui.ctx().copy_text(address);
                }
                preview.error_controls(ui,&path);
                if let Some(merged) = selection.merged_cache() {
                    if ui.link(tr("音视已合并缓存")).on_hover_text(merged.display().to_string()).clicked() {
                        if let Err(error) = reveal_file(&merged) {
                            self.network_errors.insert(job_key.clone(), error.to_string());
                        }
                    }
                }
                for (track, label) in [
                    (crate::network_video::Track::Video, if preview.audio_only_codec().is_some(){"音频已缓存"}else{"视频已缓存"}),
                    (crate::network_video::Track::Audio, "音频已缓存"),
                ] {
                    if let Some(cached_path) = selection.track_cache(track) {
                        let response = ui.add(egui::Label::new(
                            egui::RichText::new(tr(label)).underline().color(ui.visuals().hyperlink_color))
                            .sense(egui::Sense::click()))
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(format!("{}\n{}", tr("打开文件所在目录"), cached_path.display()));
                        if response.clicked() {
                            if let Err(error) = reveal_file(&cached_path) {
                                self.network_errors.insert(job_key.clone(), error.to_string());
                            }
                        }
                    }
                }
                preview.frame_index_status(ui);
            });
            if let Some(error) = self.network_errors.get(&job_key) {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        }
        if let Some(player)=&tab.tvbox_player{player.lock().unwrap_or_else(|e|e.into_inner()).render(ui,preview,&path,fullscreen);}else{preview.show(ui, &path);}
    }

    pub fn poll_network_downloads(&mut self, ctx: &egui::Context) {
        self.tvbox.sync_episode_settings(ctx);
        self.network_downloads.retain(|path, job| {
            match job.poll() {
                Some(result) => {
                    if let Err(error) = result { self.network_errors.insert(path.clone(), error); }
                    false
                }
                None => true,
            }
        });
        if !self.network_downloads.is_empty() { ctx.request_repaint_after(std::time::Duration::from_millis(100)); }
    }

    pub fn network_downloads_active(&self) -> bool { !self.network_downloads.is_empty() }
    pub fn cancel_network_downloads(&mut self) { self.network_downloads.clear(); }
    pub fn show(&mut self, ui: &mut egui::Ui, path: &Path, text: &str) {
        if crate::reading::is_project(path) { self.reading.show(ui,path); return; }
        if crate::tvbox::is_project(path) {self.tvbox.show(ui,path);return;}
        if crate::media_preview::floating::tab_placeholder(ui,path){return;}
        if is_atlas_project(path) { self.atlas_projects.show_tab(ui,path,self.session_image_fit); return; }
        if is_tile_project(path) {self.tile_projects.entry(path.to_owned()).or_insert_with(||graphic_editor::project_preview::ProjectPreview::new(path,ui.ctx())).show(ui,path);return;}
        if crate::media_preview::is_project(path) {crate::media_preview::show_project_tab(ui,path);return;}
        let browsed = if is_browsable_image(path) { Some(self.browser.show(ui,path)) } else { None };
        self.select_image_preview(browsed.as_deref());
        let path = browsed.as_deref().unwrap_or(path);
        self.svgs.retain(|other, _| other == path);
        // Retain the last displayed image until the requested image has a texture.
        if !is_browsable_image(path) || !self.browser.is_multiple()
            || self.displayed_image.as_ref().is_some_and(|previous| previous.parent()!=path.parent()) {
            self.displayed_image=None;
        }
        self.update_image_cache(ui.ctx(),path);
        if crate::playlist::is_playlist(path){let mut keep=self.kept_music.as_deref()==Some(path);
            self.playlists.show(ui,path,false,&mut keep);
            self.set_keep_music(path,keep);
            return;}
        if crate::media_preview::is_media(path) {
            let preview=self.media.entry(path.to_owned()).or_insert_with(|| crate::media_preview::Preview::new(path));
            let mut keep=self.kept_music.as_deref()==Some(path);
            self.playlists.show_creator(ui,path,preview,&mut keep);
            self.set_keep_music(path,keep);
            return;
        }
        if !crate::model_preview::is_model(path) && !is_text(path) && !is_browsable_image(path) && !is_office_document(path) && !matches!(extension(path).as_str(), "csv" | "tsv" | "psv"){file_context_menu(&ui.heading(path.file_name().unwrap_or_default().to_string_lossy()),path);}
        self.models.retain(|other,_|other==path);
        if crate::model_preview::is_model(path) {
            let paint=ui.horizontal(|ui| {
                file_context_menu(&ui.heading(path.file_name().unwrap_or_default().to_string_lossy()),path);
                ui.button(crate::localization::tr("绘制贴图")).clicked()
            }).inner;
            if paint {
                let textures=self.models.get(path).map(|preview|preview.painting_textures()).unwrap_or_default();
                let bound = self.models.get(path).and_then(|preview|preview.painting_texture());
                if let Some(texture) = bound.or_else(||rfd::FileDialog::new().add_filter("Texture", &["psd", "png", "tga", "jpg", "jpeg", "bmp"]).pick_file()) {
                    let entry = self.model_painting.entry(path.to_owned())
                        .or_insert_with(|| (texture.clone(), Default::default()));
                    if entry.0 != texture && entry.1.active() {
                        entry.1.open = true;
                    } else {
                        entry.0 = texture.clone();
                        entry.1.open_model(path, &texture, &textures);
                    }
                }
            }
            let refresh=ui.ctx().data_mut(|d|d.remove_temp::<PathBuf>(egui::Id::new("model_refresh")));
            if refresh.as_deref()==Some(path){self.models.remove(path);}
            let reload=self.models.entry(path.to_owned()).or_insert_with(||crate::model_preview::Preview::new(ui.ctx(),path)).show(ui);
            if reload {self.models.remove(path);}
            return;
        }
        if crate::spine_preview::is_spine(path) || crate::spine_preview::is_data_asset(text) {
            self.spine.retain(|other,_|other==path);
            let catalog=ui.ctx().data_mut(|data|data.get_temp::<Arc<HashMap<String,PathBuf>>>(egui::Id::new("asset_catalog")));
            if crate::spine_preview::is_data_asset(text) && catalog.is_none() {ui.spinner();ui.label("正在索引 Spine 资源…");return;}
            let refresh=ui.ctx().data_mut(|d|d.remove_temp::<PathBuf>(egui::Id::new("spine_refresh")));
            if refresh.as_deref()==Some(path){self.spine.remove(path);}
            let reload=match self.spine.entry(path.to_owned()).or_insert_with(|| {
                if crate::spine_preview::is_data_asset(text) {crate::spine_preview::Preview::load_asset(ui.ctx(),path,text,catalog.as_ref().unwrap())}
                else {crate::spine_preview::Preview::load(ui.ctx(),path)}
            }) {
                Ok(preview)=>preview.show(ui),
                Err(error)=>{ui.colored_label(Color32::RED,error.as_str());ui.button(crate::localization::tr("重载")).clicked()},
            };
            if reload {self.spine.remove(path);ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("spine_reload_request"),true));}
            return;
        }
        self.spine.clear();
        self.spreadsheets.retain(|other,_|other==path);
        if extension(path)=="rtf"{self.rtf.show(ui,path);return;}
        if is_spreadsheet(path){self.spreadsheets.entry(path.to_owned()).or_default().show(ui,path);return;}
        self.pdfs.retain(|other, _| other == path);
        if is_paged_document(path) { self.pdfs.entry(path.to_owned()).or_default().show(ui,path); return; }
        self.svgs.retain(|other, _| other == path);
        if extension(path) == "svg" {
            self.svgs.entry(path.to_owned()).or_default().show(ui, path);
            return;
        }
        if matches!(extension(path).as_str(), "csv" | "tsv" | "psv") {
            ui.push_id(path, |ui| self.table.show(ui, text, match extension(path).as_str() { "tsv" => '\t', "psv" => '|', _ => ',' }));
            return;
        }
        if !is_image(path) {
            let id=egui::Id::new("text_reading_settings");
            let mut reading=ui.ctx().data_mut(|d|d.get_temp::<TextReading>(id)).unwrap_or_else(TextReading::load);
            let mut changed=false;
            ui.horizontal_wrapped(|ui|{
                file_context_menu(&ui.heading(path.file_name().unwrap_or_default().to_string_lossy()),path);
                if ui.button(crate::localization::tr("重载")).clicked(){ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("text_reload_request"),true));}
                if extension(path)=="md" {
                    ui.selectable_value(&mut self.markdown.source,false,crate::localization::tr("排版预览"));
                    ui.selectable_value(&mut self.markdown.source,true,crate::localization::tr("源码"));
                }
                ui.label(crate::localization::tr("字号"));
                changed|=ui.add(egui::DragValue::new(&mut reading.size).range(10.0..=48.0).speed(0.5)).changed();
                ui.label(crate::localization::tr("行间距"));
                changed|=ui.add(egui::DragValue::new(&mut reading.line).range(1.0..=2.5).speed(0.05).suffix("×")).changed();
                ui.label(crate::localization::tr("段落间距"));
                changed|=ui.add(egui::DragValue::new(&mut reading.paragraph).range(0.0..=32.0).speed(0.5)).changed();
            });
            if changed{reading.save();}
            ui.ctx().data_mut(|d|d.insert_temp(id,reading.clone()));
            egui::ScrollArea::both().id_salt(("reference_text", path)).auto_shrink([false, false]).show(ui, |ui| {
                if extension(path)=="md" && !self.markdown.source {self.markdown.show(ui,path,text,&reading);return;}
                let language = syntax_language(path);
                let mut job=if matches!(language.as_str(), "shader" | "hlsl" | "cginc" | "compute" | "glsl") {
                    shader_layout(ui,text)
                } else {
                    let theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(ui.ctx(), ui.style());
                    egui_extras::syntax_highlighting::highlight(ui.ctx(),ui.style(),&theme,text,&language)
                };
                reading.apply(&mut job);
                ui.add(egui::Label::new(job).selectable(true));
            });
            return;
        }
        let can_open_preview=self.images.values().filter(|t|t.editor.open||t.editor.busy()).count()<10;
        let can_optimize = !self.images.iter().any(|(image, tab)| {
            image.parent() == path.parent() && extension(image) == "png"
                && (tab.editor.open || tab.editor.busy() || tab.info.writing())
        });
        let tab = self.images.entry(path.to_owned()).or_default();
        tab.sync_preview(self.session_image_channel, self.session_image_apply_alpha, path, ui.ctx());
        if !tab.zoom_initialized {
            tab.reset_scale(self.session_image_fit);
        }
        if let Some(message)=nine_slice::Editor::refresh_message(ui.ctx(),path) {
            tab.original=None;tab.pending=None;tab.texture=None;tab.error=None;
            tab.editor.replaced(message);tab.reset_scale(self.session_image_fit);
        }
        if tab.pending.is_none() && tab.original.is_none() && tab.error.is_none() { tab.load(path.to_owned(), ui.ctx().clone()); }
        if let Some(result) = tab.pending.as_ref().and_then(|receiver| receiver.try_recv().ok()) {
            tab.pending = None;
            match result {
                Ok((original, display)) => {
                    tab.original = Some(original);
                    tab.texture = Some(CanvasTexture::new(display));
                    ui.ctx().request_repaint();
                }
                // A speculative size limit must never become a foreground error.
                Err(error) if error.is_empty() => tab.load(path.to_owned(),ui.ctx().clone()),
                Err(error) => tab.error = Some(error),
            }
        }
        ui.horizontal_wrapped(|ui| {
            file_context_menu(&ui.heading(path.file_name().unwrap_or_default().to_string_lossy()),path);
            if ui.add_enabled(!tab.editor.busy(),egui::Button::new(crate::localization::tr("重载"))).clicked() { tab.info=Default::default();tab.original = None; tab.editor.reset(); if !tab.graphic_editor.active(){tab.graphic_editor=Default::default();} tab.load(path.to_owned(), ui.ctx().clone()); }
            let read_only_notice = match extension(path).as_str() {
                "psd" => Some(("PSD 合成预览", "可通过“编辑图像”打开受支持的 PSD 像素图层。")),
                "psb" => Some(("PSB 合成图只读预览", "PSB仅预览已保存的合成图，不支持图层编辑或原位写回。")),
                "ico" => Some(("ICO图标只读预览", "ICO 仅支持查看图标，不提供图片扩展工具。")),
                _ => None,
            };
            if let Some((label, detail)) = read_only_notice {
                let accent = if ui.visuals().dark_mode {
                    egui::Color32::from_rgb(151, 202, 207)
                } else {
                    egui::Color32::from_rgb(29, 102, 110)
                };
                let border = ui.visuals().window_fill.lerp_to_gamma(accent, 0.55_f32);
                egui::Frame::new()
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(3)
                    .inner_margin(egui::Margin::symmetric(5, 1))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(crate::localization::tr(label)).small().color(accent))
                    })
                    .response
                    .on_hover_text(crate::localization::tr(detail));
            }
            if is_bitmap(path) {
            if ui.add_enabled(tab.original.is_some()&&(tab.editor.open||can_open_preview)&&!self.browser.optimizing(), egui::Button::new(crate::localization::tr("九宫格精简"))).clicked() {
                tab.editor.open = true;
                crate::native_window::wake(ui.ctx(),egui::Id::new(("nine_slice",path)));
                if tab.channel != Channel::Rgba {tab.channel=Channel::Rgba;tab.load(path.to_owned(),ui.ctx().clone());}
            }
            if ui.add_enabled(tab.original.is_some(),egui::Button::new(crate::localization::tr("四方连续图"))).clicked() {
                tab.seamless.open=true;
                crate::native_window::wake(ui.ctx(),egui::Id::new(("seamless",path)));
            }
            if WATERMARK_ENTRY_ENABLED&&ui.add_enabled(tab.original.is_some(),egui::Button::new(crate::localization::tr("去水印"))).clicked(){
                tab.watermark.open=true;crate::native_window::wake(ui.ctx(),egui::Id::new(("watermark",path)));
            }
            if ui.add_enabled(tab.original.is_some(),egui::Button::new(crate::localization::tr("序列图集"))).clicked() {
                tab.sequence.open=true;
                crate::native_window::wake(ui.ctx(),egui::Id::new(("sequence",path)));
            }
            }
            if (is_bitmap(path)||is_psd(path)) && ui.add_enabled(tab.original.is_some()||is_psd(path),egui::Button::new(crate::localization::tr("编辑图像"))).clicked() {
                tab.graphic_editor.open_image_tab(path);
                crate::native_window::wake(ui.ctx(),egui::Id::new(("pixel_tile",path)));
            }
        });
        let old_fit = self.session_image_fit;
        let old_preview = (self.session_image_channel, self.session_image_apply_alpha);
        ui.horizontal_wrapped(|ui| {
            tab.canvas.controls(ui, &mut self.session_image_channel, &mut self.session_image_apply_alpha, &mut self.session_image_fit, tab.pending.is_none() && !tab.editor.open && !tab.editor.busy());
            if is_browsable_image(path) {
                self.browser.controls(ui);
                self.browser.optimization_button(ui, can_optimize);
            }
        });
        let displayed_channel = tab.texture.as_ref().filter(|_| tab.channel == self.session_image_channel).map(|_| tab.channel);
        if tab.info.show(ui,path,displayed_channel,is_bitmap(path)&&!tab.editor.open&&!tab.editor.busy()&&!self.browser.optimizing()){
            tab.original=None;tab.load(path.to_owned(),ui.ctx().clone());self.browser.invalidate_thumbnail(path);
        }
        let browsing=is_browsable_image(path) && self.browser.is_multiple();
        let available=ui.available_rect_before_wrap();
        let strip_height=if browsing {56.0_f32.min(available.height().max(0.0))} else {0.0};
        if browsing {
            let strip=egui::Rect::from_min_max(egui::pos2(available.left(),available.bottom()-strip_height),available.max);
            let mut strip_ui=ui.new_child(egui::UiBuilder::new().id_salt("image_strip").max_rect(strip).layout(egui::Layout::top_down(egui::Align::Min)));
            strip_ui.set_clip_rect(strip.intersect(ui.clip_rect()));
            if !ui.visuals().dark_mode {strip_ui.painter().rect_filled(strip,0.0,ui.visuals().panel_fill);}
            self.browser.strip(&mut strip_ui);
        }
        let reload=false;
        if reload {tab.original=None;tab.canvas.reset(true);tab.load(path.to_owned(),ui.ctx().clone());}
        if let Some(error) = &tab.error { ui.label(error); }
        if tab.texture.is_some() { self.displayed_image=Some(path.to_owned()); }
        let preview_changed = old_preview != (self.session_image_channel, self.session_image_apply_alpha);
        if preview_changed { self.image_prefetch = None; }
        if old_fit != self.session_image_fit || preview_changed {
            for (cached_path, cached) in &mut self.images {
                if old_fit != self.session_image_fit { cached.reset_scale(self.session_image_fit); }
                if preview_changed { cached.sync_preview(self.session_image_channel, self.session_image_apply_alpha, cached_path, ui.ctx()); }
            }
        }
        let display_path=if browsing {self.displayed_image.as_deref().unwrap_or(path)} else {path};
        let tab=self.images.get_mut(display_path).expect("displayed image tab");
        let Some(texture) = &tab.texture else { ui.spinner(); return; };
        let position = if browsing { self.browser.position(display_path) } else { None };
        let (badge, _, _) = tab.canvas.show(ui, egui::vec2(available.width(), available.height()-strip_height), texture, tab.channel, position, |_, _| {});
        if browsing {
            let left=egui::Rect::from_center_size(egui::pos2(badge.left()-12.0-badge.height()*0.5,badge.center().y),egui::Vec2::splat(badge.height()));
            let right=egui::Rect::from_center_size(egui::pos2(badge.right()+12.0+badge.height()*0.5,badge.center().y),egui::Vec2::splat(badge.height()));
            self.browser.navigate(ui,left,right);
        }
    }
}

fn shader_layout(ui: &egui::Ui, text: &str) -> egui::text::LayoutJob {
    static TOKENS: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let tokens = TOKENS.get_or_init(|| regex::Regex::new(r#"(?s:/\*.*?\*/)|//[^\n]*|"(?:\\.|[^"\\])*"|#[ \t]*[A-Za-z_]+|\b[A-Za-z_][A-Za-z_0-9]*\b|\b(?:0[xX][0-9a-fA-F]+|\d+(?:\.\d*)?(?:[eE][+-]?\d+)?[fFhHuU]?)\b"#).unwrap());
    let dark = ui.visuals().dark_mode;
    let keyword = if dark { Color32::from_rgb(197,134,192) } else { Color32::from_rgb(128,32,145) };
    let string = if dark { Color32::from_rgb(206,145,120) } else { Color32::from_rgb(160,65,25) };
    let comment = if dark { Color32::from_rgb(106,153,85) } else { Color32::from_rgb(65,120,50) };
    let number = if dark { Color32::from_rgb(181,206,168) } else { Color32::from_rgb(65,115,60) };
    let kind = if dark { Color32::from_rgb(78,201,176) } else { Color32::from_rgb(0,115,125) };
    let mut job = egui::text::LayoutJob::default();
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let mut append = |value: &str, color| job.append(value, 0.0, egui::TextFormat { font_id: font.clone(), color, ..Default::default() });
    let mut end = 0;
    for token in tokens.find_iter(text) {
        append(&text[end..token.start()], ui.visuals().text_color());
        let value = token.as_str();
        let color = if value.starts_with("//") || value.starts_with("/*") { comment }
            else if value.starts_with('"') { string }
            else if value.starts_with('#') || matches!(value,
                "Shader"|"Properties"|"SubShader"|"Pass"|"Tags"|"LOD"|"Fallback"|"FallBack"|"CustomEditor"|"UsePass"|"GrabPass"|
                "CGPROGRAM"|"ENDCG"|"CGINCLUDE"|"HLSLPROGRAM"|"ENDHLSL"|"HLSLINCLUDE"|
                "Cull"|"ZWrite"|"ZTest"|"Blend"|"BlendOp"|"ColorMask"|"Offset"|"Stencil"|"Ref"|"Comp"|"Fail"|"ZFail"|"ReadMask"|"WriteMask"|
                "Lighting"|"Fog"|"Name"|"On"|"Off"|"Front"|"Back"|"Always"|"Equal"|"NotEqual"|"Less"|"LEqual"|"Greater"|"GEqual"|"Keep"|"Replace"|
                "struct"|"return"|"if"|"else"|"for"|"while"|"do"|"break"|"continue"|"discard"|"const"|"static"|"uniform"|"in"|"out"|"inout"|"true"|"false") { keyword }
            else if value.as_bytes().first().is_some_and(u8::is_ascii_digit) { number }
            else if matches!(value, "Float"|"Range"|"Int"|"Integer"|"Color"|"Vector"|"void"|"sampler2D"|"samplerCUBE"|"Texture2D"|"TextureCube"|"SamplerState")
                || ["float","half","fixed","int","uint","bool","vec","mat"].iter().any(|prefix| value.strip_prefix(prefix).is_some_and(|suffix| suffix.chars().all(|c| c.is_ascii_digit() || c=='x'))) { kind }
            else { ui.visuals().text_color() };
        append(value, color);
        end = token.end();
    }
    append(&text[end..], ui.visuals().text_color());
    job
}

#[cfg(test)]
mod physical_image_zoom_tests {
    #[test]
    fn preview_scale_resets_cached_image_zoom_and_pan() {
        let mut assets = super::Assets::default();
        assets.set_default_image_fit(true);
        for name in ["first.png", "second.png"] {
            let mut tab = super::ImageTab::default();
            tab.canvas.zoom = Some(4.0);
            tab.canvas.pan = eframe::egui::vec2(20.0, 30.0);
            assets.images.insert(name.into(), tab);
        }
        for tab in assets.images.values_mut() { tab.reset_scale(false); }
        assert!(assets.images.values().all(|tab| tab.canvas.zoom == Some(1.0) && tab.canvas.pan == eframe::egui::Vec2::ZERO));
        for tab in assets.images.values_mut() { tab.reset_scale(true); }
        assert!(assets.images.values().all(|tab| tab.canvas.zoom.is_none()));
    }

    #[test]
    fn image_tabs_share_channels_and_alpha() {
        let ctx = eframe::egui::Context::default();
        let mut tabs = [super::ImageTab::default(), super::ImageTab::default()];
        for tab in &mut tabs {
            tab.sync_preview(super::Channel::G, true, std::path::Path::new("not-loaded.png"), &ctx);
            assert!(tab.apply_alpha);
            assert!(tab.channel == super::Channel::G);
            assert!(tab.pending.is_none());
        }
    }

    use super::*;
    #[test]
    fn one_hundred_percent_maps_source_to_physical_pixels_at_all_dpi(){
        for dpi in [1.0,1.25,1.5,2.0]{
            let rect=image_display_rect(egui::pos2(312.37,283.19),egui::vec2(863.0,451.0),1.0,dpi);
            assert!((rect.width()*dpi-863.0).abs()<0.001);
            assert!((rect.height()*dpi-451.0).abs()<0.001);
            assert!((rect.left()*dpi-(rect.left()*dpi).round()).abs()<0.001);
            assert!((rect.top()*dpi-(rect.top()*dpi).round()).abs()<0.001);
        }
    }
    #[test]
    fn integer_zoom_retains_exact_physical_pixel_blocks(){
        let rect=image_display_rect(egui::pos2(12.3,45.6),egui::vec2(16.0,24.0),8.0,1.5);
        assert!((rect.width()*1.5-128.0).abs()<0.001);
        assert!((rect.height()*1.5-192.0).abs()<0.001);
    }
}
