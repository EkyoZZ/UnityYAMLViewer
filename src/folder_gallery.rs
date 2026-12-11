//! Folder-only navigation and a virtualized, lazily decoded masonry file pane.
use super::*;
#[path = "folder_video.rs"]
mod video;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq)]
struct ListingKey {
    roots: Vec<(usize, PathBuf, String)>,
    recursive: bool,
}
struct ScanBatch {
    files: Vec<Card>,
    errors: usize,
}
struct ListingJob {
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<ScanBatch>,
}
impl Drop for ListingJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
#[derive(Clone)]
struct Card {
    directory: bool,
    path: PathBuf,
    root: usize,
    name: String,
}
struct Decoded {
    frames: Vec<egui::ColorImage>,
    delays: Vec<Duration>,
    limited: bool,
    preview_only: bool,
}
struct Thumbnail {
    texture: egui::TextureHandle,
    animation: Decoded,
    elapsed: Duration,
    current: usize,
    last_tick: Instant,
    last_visible: u64,
}
impl Thumbnail {
    fn bytes(&self) -> usize {
        self.animation
            .frames
            .iter()
            .map(|image| image.pixels.len() * 4)
            .sum()
    }
    fn animate(&mut self, ui: &egui::Ui, frame: u64, enabled: bool) {
        let now = Instant::now();
        if !enabled && self.current!=0 {
            self.current=0;
            self.elapsed=Duration::ZERO;
            self.texture.set(self.animation.frames[0].clone(),egui::TextureOptions::LINEAR);
        }
        if !enabled {self.elapsed=Duration::ZERO;}
        if enabled && self.animation.frames.len() > 1 {
            if self.last_visible == frame.saturating_sub(1) {
                self.elapsed += now.saturating_duration_since(self.last_tick);
            }
            let total: Duration = self.animation.delays.iter().copied().sum();
            let elapsed = self.elapsed.as_millis() % total.as_millis().max(1);
            self.elapsed = Duration::from_millis(elapsed as u64);
            let mut end = Duration::ZERO;
            let index = self
                .animation
                .delays
                .iter()
                .position(|delay| {
                    end += *delay;
                    self.elapsed < end
                })
                .unwrap_or(0);
            if index != self.current {
                self.current = index;
                self.texture.set(
                    self.animation.frames[index].clone(),
                    egui::TextureOptions::LINEAR,
                );
            }
            ui.ctx().request_repaint_after(
                end.saturating_sub(self.elapsed)
                    .max(Duration::from_millis(10)),
            );
        }
        self.last_tick = now;
        // A paused GIF must not accumulate time when its playback slot is unavailable.
        self.last_visible = if enabled { frame } else { 0 };
    }
}
#[derive(Default)]
pub(super) struct Gallery {
    prefab_previews: super::prefab_preview::Previews,
    pub selected: Option<(usize, PathBuf)>,
    pub(super) reveal: Option<(usize, PathBuf)>,
    tree_rows: Vec<Row>,
    tree_pending: Vec<Vec<usize>>,
    tree_valid: bool,
    key: Option<ListingKey>,
    scan: Option<ListingJob>,
    files: Vec<Card>,
    errors: usize,
    query: String,
    matches: Vec<usize>,
    layout: Vec<Vec<(usize, egui::Rect)>>,
    layout_width: f32,
    layout_valid: bool,
    content_height: f32,
    thumbs: HashMap<PathBuf, Option<Thumbnail>>,
    ratios: HashMap<PathBuf, f32>,
    touched: HashMap<PathBuf, u64>,
    frame: u64,
    gif_paths: Vec<PathBuf>,
    gif_started: Option<Instant>,
    media_hover: Option<(PathBuf, Instant)>,
    pending: Option<mpsc::Receiver<(PathBuf, Option<Decoded>)>>,
}
impl Gallery {
    pub fn suspend_previews(&mut self) {
        self.prefab_previews.suspend();
        self.gif_started = None;
        self.media_hover = None;
        for thumbnail in self.thumbs.values_mut().flatten() {
            thumbnail.last_visible = 0;
            thumbnail.last_tick = Instant::now();
        }
    }
    pub fn invalidate_tree(&mut self) {
        self.tree_valid = false;
    }
    pub fn invalidate_listing(&mut self) {
        self.key = None;
        self.scan = None;
        self.tree_valid = false;
    }
    pub fn refresh(&mut self) {
        let selected = self.selected.clone();
        *self = Self::default();
        self.selected = selected.clone();
        self.reveal = selected;
    }
    fn prepare_listing(&mut self, key: ListingKey, query: &str, ctx: &egui::Context) {
        let mut changed = false;
        if self.key.as_ref() != Some(&key) {
            self.scan = None;
            self.files.clear();
            self.errors = 0;
            self.key = Some(key.clone());
            let (tx, receiver) = mpsc::sync_channel(4);
            let cancel = Arc::new(AtomicBool::new(false));
            let worker_cancel = cancel.clone();
            self.scan = Some(ListingJob { cancel, receiver });
            let ctx = ctx.clone();
            std::thread::spawn(move || scan_files(key, tx, worker_cancel, ctx));
            changed = true;
        }
        // Bound main-thread work even when a fast scan is far ahead of painting.
        for _ in 0..4 {
            let Some(job) = &self.scan else { break };
            match job.receiver.try_recv() {
                Ok(batch) => {
                    self.files.extend(batch.files);
                    self.errors += batch.errors;
                    changed = true;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.scan = None;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        if changed || self.query != query {
            self.query = query.to_owned();
            self.matches = self
                .files
                .iter()
                .enumerate()
                .filter_map(|(index, file)| filename_matches(&file.name, query).then_some(index))
                .collect();
            self.matches.sort_by_key(|&index|!self.files[index].directory);
            self.layout_valid = false;
        }
        if self.scan.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
    fn prepare_layout(&mut self, width: f32) {
        if self.layout_valid && self.layout_width == width {
            return;
        }
        let gap = 10.;
        let columns = ((width + gap) / (300. + gap)).round().max(1.) as usize;
        let card_width = ((width - gap * (columns - 1) as f32) / columns as f32).max(1.);
        self.layout = vec![Vec::new(); columns];
        let mut bottoms = vec![0_f32; columns];
        for &index in &self.matches {
            let column = bottoms
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .unwrap()
                .0;
            let ratio = self.ratios.get(&self.files[index].path).copied().unwrap_or(
                if super::prefab_preview::supported(&self.files[index].path) {
                    1.0
                } else {
                    0.85
                },
            );
            let height = (card_width - 8.).max(1.) * ratio + 8. + 30.;
            let rect = egui::Rect::from_min_size(
                egui::pos2(column as f32 * (card_width + gap), bottoms[column]),
                egui::vec2(card_width, height),
            );
            self.layout[column].push((index, rect));
            bottoms[column] += height + gap;
        }
        self.content_height = bottoms.into_iter().fold(0_f32, f32::max);
        self.layout_width = width;
        self.layout_valid = true;
    }
    fn poll_thumbnail(&mut self, ctx: &egui::Context) {
        let result = match self.pending.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok(result)) => Some(result),
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.pending = None;
                None
            }
            _ => None,
        };
        if let Some((path, decoded)) = result {
            self.pending = None;
            if decoded.is_none() {
                if let Some(Some(existing))=self.thumbs.get_mut(&path) {
                    existing.animation.preview_only=false;
                    return;
                }
            }
            self.thumbs.remove(&path);
            let bytes = decoded.as_ref().map_or(0, |image| {
                image
                    .frames
                    .iter()
                    .map(|frame| frame.pixels.len() * 4)
                    .sum::<usize>()
            });
            while self.thumbs.len() >= 192
                || self
                    .thumbs
                    .values()
                    .flatten()
                    .map(Thumbnail::bytes)
                    .sum::<usize>()
                    + bytes
                    > 64 * 1024 * 1024
            {
                let Some(evicted) = self
                    .thumbs
                    .keys()
                    .min_by_key(|path| self.touched.get(*path).copied().unwrap_or(0))
                    .cloned()
                else {
                    break;
                };
                self.thumbs.remove(&evicted);
                self.touched.remove(&evicted);
            }
            let thumbnail = decoded.map(|animation| {
                let image = &animation.frames[0];
                let ratio = image.size[1] as f32 / image.size[0].max(1) as f32;
                if self.ratios.insert(path.clone(), ratio) != Some(ratio) {
                    self.layout_valid = false;
                }
                Thumbnail {
                    texture: ctx.load_texture(
                        format!("folder-thumb:{}", path.display()),
                        image.clone(),
                        egui::TextureOptions::LINEAR,
                    ),
                    animation,
                    elapsed: Duration::ZERO,
                    current: 0,
                    last_tick: Instant::now(),
                    last_visible: 0,
                }
            });
            self.thumbs.insert(path, thumbnail);
        }
    }
}
fn scan_files(
    key: ListingKey,
    tx: mpsc::SyncSender<ScanBatch>,
    cancel: Arc<AtomicBool>,
    ctx: egui::Context,
) {
    for (root, path, ignored) in key.roots {
        let ignored = rules(&ignored);
        let mut stack = vec![path];
        while let Some(directory) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let mut batch = ScanBatch {
                files: Vec::new(),
                errors: 0,
            };
            match read_directory(&directory) {
                Ok(children) => {
                    let mut directories = Vec::new();
                    for node in children {
                        if cancel.load(Ordering::Relaxed) {
                            return;
                        }
                        if node.directory {
                            if key.recursive {
                                directories.push(node.path.clone());
                            }
                        }
                        if if node.directory {!key.recursive} else {!ignored_file(&node.path, &ignored)} {
                            let name = node
                                .path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_lowercase();
                            batch.files.push(Card {
                                directory: node.directory,
                                path: node.path,
                                root,
                                name,
                            });
                            if batch.files.len() == 128 {
                                if tx.send(batch).is_err() {
                                    return;
                                }
                                ctx.request_repaint();
                                batch = ScanBatch {
                                    files: Vec::new(),
                                    errors: 0,
                                };
                            }
                        }
                    }
                    stack.extend(directories.into_iter().rev());
                }
                Err(_) => batch.errors += 1,
            }
            if !batch.files.is_empty() || batch.errors > 0 {
                if tx.send(batch).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        }
    }
    ctx.request_repaint();
}
fn raster(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "bmp" | "tga" | "webp" | "ico" | "gif" | "psd" | "psb"
    )
}
fn parent_within_root(path:&Path,root:&Path)->Option<PathBuf> {
    if path==root || !path.starts_with(root) {return None;}
    path.parent().filter(|parent|parent.starts_with(root)).map(Path::to_owned)
}
fn color_image(image: image::DynamicImage, gif: bool) -> egui::ColorImage {
    let image = image
        .thumbnail(if gif { 160 } else { 320 }, if gif { 320 } else { 640 })
        .to_rgba8();
    egui::ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}
fn thumbnail(path: &Path, animate: bool) -> Option<Decoded> {
    if video::supported(path) {return video::decode(path,animate);}
    if crate::asset_viewer::is_psd(path) || crate::asset_viewer::is_psb(path) {
        let image = crate::asset_viewer::psd::load_bounded(path, 320, 640).ok()?;
        let frame = egui::ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        );
        return Some(Decoded {
            frames: vec![frame],
            delays: vec![Duration::from_secs(1)],
            limited: false,
            preview_only: false,
        });
    }
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(128 * 1024 * 1024);
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    reader.limits(limits.clone());
    if reader.format() == Some(image::ImageFormat::Gif) {
        use image::{AnimationDecoder, ImageDecoder};
        let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
        let mut decoder = image::codecs::gif::GifDecoder::new(file).ok()?;
        decoder.set_limits(limits).ok()?;
        let mut decoded = Decoded {
            frames: Vec::new(),
            delays: Vec::new(),
            limited: false,
            preview_only: !animate,
        };
        let mut bytes = 0;
        for frame in decoder.into_frames() {
            let frame = frame.ok()?;
            let (numerator, denominator) = frame.delay().numer_denom_ms();
            let delay = Duration::from_secs_f64(
                (numerator as f64 / denominator.max(1) as f64 / 1000.).max(0.02),
            );
            let image = color_image(image::DynamicImage::ImageRgba8(frame.into_buffer()), true);
            bytes += image.pixels.len() * 4;
            if decoded.frames.len() >= 256 || bytes > 8 * 1024 * 1024 {
                decoded.frames.truncate(1);
                decoded.delays.truncate(1);
                decoded.limited = true;
                break;
            }
            decoded.frames.push(image);
            decoded.delays.push(delay);
            if !animate {
                break;
            }
        }
        if decoded.frames.is_empty() {
            None
        } else {
            Some(decoded)
        }
    } else {
        Some(Decoded {
            frames: vec![color_image(reader.decode().ok()?, false)],
            delays: vec![Duration::from_secs(1)],
            limited: false,
            preview_only: false,
        })
    }
}
fn flatten_directories(
    node: &mut Node,
    route: &mut Vec<usize>,
    depth: usize,
    ctx: &egui::Context,
    rows: &mut Vec<Row>,
    pending: &mut Vec<Vec<usize>>,
) {
    rows.push(Row::Node {
        route: route.clone(),
        depth,
    });
    if !node.expanded.unwrap_or(depth == 0) {
        return;
    }
    node.poll(ctx);
    if node.pending.is_some() {
        pending.push(route.clone());
    }
    if let Some(children) = &mut node.children {
        for (index, child) in children
            .iter_mut()
            .enumerate()
            .filter(|(_, node)| node.directory)
        {
            route.push(index);
            flatten_directories(child, route, depth + 1, ctx, rows, pending);
            route.pop();
        }
    } else {
        rows.push(Row::Status {
            depth: depth + 1,
            text: if node.error.is_some() {
                tr("目录扫描失败")
            } else {
                tr("正在扫描目录…")
            }
            .into(),
        });
    }
}
impl FolderBrowser {
    pub(super) fn reveal_gallery_directory(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let (root, path) = self.gallery.reveal.clone()?;
        let Some(mut node) = self.roots.get_mut(root) else {
            self.gallery.reveal = None;
            return None;
        };
        if !path.starts_with(&node.path) {
            self.gallery.reveal = None;
            return None;
        }
        loop {
            if !node.expanded.unwrap_or(false) {
                node.expanded = Some(true);
                self.gallery.tree_valid = false;
                self.rows_valid = false;
            }
            if node.path == path {
                self.gallery.reveal = None;
                return Some(path);
            }
            if node.poll(ctx) {
                self.gallery.tree_valid = false;
                self.rows_valid = false;
            }
            if node.pending.is_some() {
                return None;
            }
            let Some(child) = node.children.as_mut().and_then(|children| {
                children
                    .iter_mut()
                    .find(|child| child.directory && path.starts_with(&child.path))
            }) else {
                self.gallery.reveal = None;
                return None;
            };
            node = child;
        }
    }
    pub(super) fn show_directory_tree(&mut self, ui: &mut egui::Ui, remove: &mut Option<usize>) {
        if self.gallery.selected.as_ref().is_none_or(|(root, path)| {
            self.roots
                .get(*root)
                .is_none_or(|node| !path.starts_with(&node.path))
        }) {
            self.gallery.selected = self.roots.first().map(|root| (0, root.path.clone()));
        }
        let reveal = self.reveal_gallery_directory(ui.ctx());
        for route in std::mem::take(&mut self.gallery.tree_pending) {
            if let Some(node) = node_at(&mut self.roots, &route) {
                if node.poll(ui.ctx()) {
                    self.gallery.tree_valid = false;
                    self.rows_valid = false;
                }
                if node.pending.is_some() {
                    self.gallery.tree_pending.push(route);
                }
            }
        }
        if !self.gallery.tree_valid {
            self.gallery.tree_rows.clear();
            self.gallery.tree_pending.clear();
            for (index, node) in self.roots.iter_mut().enumerate() {
                flatten_directories(
                    node,
                    &mut vec![index],
                    0,
                    ui.ctx(),
                    &mut self.gallery.tree_rows,
                    &mut self.gallery.tree_pending,
                );
            }
            self.gallery.tree_valid = true;
        }
        let height = ui.spacing().interact_size.y.max(
            ui.text_style_height(&egui::TextStyle::Button) + ui.spacing().button_padding.y * 2.,
        );
        let width = ui.available_width();
        let selected = self.gallery.selected.as_ref().map(|(_, path)| path.clone());
        let locate = reveal.as_ref().and_then(|path| {
            self.gallery.tree_rows.iter().position(|row| match row {
                Row::Node { route, .. } => {
                    node_at(&mut self.roots, route).is_some_and(|node| &node.path == path)
                }
                _ => false,
            })
        });
        let mut scroll = egui::ScrollArea::both()
            .id_salt("gallery_directory_tree")
            .auto_shrink([false, false])
            .min_scrolled_width(0.);
        if let Some(index) = locate {
            scroll = scroll
                .vertical_scroll_offset(index as f32 * (height + ui.spacing().item_spacing.y));
        }
        scroll.show_rows(ui, height, self.gallery.tree_rows.len(), |ui, range| {
            ui.set_width(width.min(ui.clip_rect().width()));
            for index in range {
                match self.gallery.tree_rows[index].clone() {
                    Row::Node { route, depth } => {
                        if let Some(node) = node_at(&mut self.roots, &route) {
                            let mut chosen = None;
                            let (removed, toggled) = ui
                                .push_id(&node.path.clone(), |ui| {
                                    ui.horizontal(|ui| {
                                        if depth > 1 {
                                            ui.add_space((depth - 1) as f32 * ui.spacing().indent);
                                        }
                                        node.show_row(
                                            ui,
                                            selected.as_deref(),
                                            &mut chosen,
                                            depth,
                                            height,
                                            false,
                                            true,
                                        )
                                    })
                                    .inner
                                })
                                .inner;
                            if removed {
                                *remove = Some(route[0]);
                            }
                            if toggled {
                                self.gallery.tree_valid = false;
                                self.rows_valid = false;
                            }
                            if let Some(path) = chosen {
                                self.gallery_active = true;
                                self.gallery.selected = Some((route[0], path));
                                self.filter.clear();
                            }
                        }
                    }
                    Row::Status { text, .. } => {
                        ui.add_sized([width.max(1.), height], egui::Label::new(text).truncate());
                    }
                    _ => (),
                }
            }
        });
    }
    pub(super) fn show_gallery(
        &mut self,
        ui: &mut egui::Ui,
        active: Option<&Path>,
    ) -> Option<(PathBuf, PathBuf)> {
        let mut query = self.filter.trim().to_lowercase();
        let mut searching = !query.is_empty();
        ui.horizontal(|ui| {
            ui.strong(tr("瀑布流"));
            ui.checkbox(&mut self.include_subdirectories, tr("显示子目录文件"));
            let parent=self.gallery.selected.as_ref().and_then(|(root,path)|{
                self.roots.get(*root).and_then(|node|parent_within_root(path,&node.path)).map(|path|(*root,path))
            });
            if let Some(parent)=parent {
                let response=ui.add_sized([22.,22.],egui::Button::new(""));
                crate::icons::paint(ui,crate::icons::Icon::ChevronLeft,response.rect.shrink(5.),ui.style().interact(&response).fg_stroke.color);
                if response.on_hover_text(tr("上一级")).clicked() {
                    self.gallery.selected=Some(parent);
                    self.gallery.reveal=self.gallery.selected.clone();
                    self.gallery.media_hover=None;
                    self.filter.clear();query.clear();searching=false;
                    ui.ctx().request_repaint();
                }
            }
            let text = if searching {
                Some(tr("搜索所有已添加目录").to_owned())
            } else {
                self.gallery
                    .selected
                    .as_ref()
                    .map(|(_, path)| display_path(path))
            };
            if let Some(text) = text {
                ui.add(egui::Label::new(text.clone()).truncate().halign(egui::Align::Min))
                .on_hover_text(text);
            }
        });
        let roots = if searching {
            self.roots
                .iter()
                .enumerate()
                .map(|(index, root)| (index, root.path.clone(), root.ignored.clone()))
                .collect()
        } else {
            self.gallery
                .selected
                .as_ref()
                .and_then(|(root, path)| {
                    self.roots
                        .get(*root)
                        .map(|node| vec![(*root, path.clone(), node.ignored.clone())])
                })
                .unwrap_or_default()
        };
        self.gallery.prepare_listing(
            ListingKey {
                roots,
                recursive: searching || self.include_subdirectories,
            },
            &query,
            ui.ctx(),
        );
        self.gallery.poll_thumbnail(ui.ctx());
        self.gallery.prefab_previews.begin(ui.ctx());
        if self.gallery.scan.is_some() {
            ui.label(tr("正在扫描目录…"));
        } else if self.gallery.matches.is_empty() {
            ui.label(if searching {
                tr("没有匹配的文件")
            } else {
                tr("空目录")
            });
        }
        if self.gallery.errors > 0 {
            ui.label(tr("部分目录无法读取，请刷新重试"));
        }
        self.gallery.frame = self.gallery.frame.saturating_add(1);
        let frame = self.gallery.frame;
        let mut open = None;
        let mut request = None;
        let scope = (
            "folder_gallery_files",
            if searching {
                None
            } else {
                self.gallery.selected.clone()
            },
            query,
            !searching && self.include_subdirectories,
        );
        egui::ScrollArea::vertical()
            .id_salt(scope)
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let width = ui.available_width().max(1.);
                self.gallery.prepare_layout(width);
                let origin = ui.cursor().min;
                // Binary-search each column; no offscreen cards or names are painted.
                let mut candidates = Vec::new();
                for column in &self.gallery.layout {
                    let start =
                        column.partition_point(|(_, rect)| rect.bottom() < viewport.top() - 150.);
                    for &(index, relative) in &column[start..] {
                        if relative.top() > viewport.bottom() + 150. {
                            break;
                        }
                        candidates.push((index, relative));
                    }
                }
                candidates.sort_by(|a, b| {
                    a.1.top()
                        .total_cmp(&b.1.top())
                        .then_with(|| a.1.left().total_cmp(&b.1.left()))
                });
                let visible: Vec<_> = candidates
                    .iter()
                    .filter(|(_, rect)| ui.is_rect_visible(rect.translate(origin.to_vec2())))
                    .collect();
                let hovered = visible
                    .iter()
                    .find(|(_, rect)| {
                        ui.ctx()
                            .pointer_hover_pos()
                            .is_some_and(|point| rect.translate(origin.to_vec2()).contains(point))
                    })
                    .map(|(index, _)| self.gallery.files[*index].path.clone());
                let hovered_media=hovered.as_ref().filter(|path|video::supported(path));
                if self.gallery.media_hover.as_ref().map(|(p,_)|p)!=hovered_media {
                    self.gallery.media_hover=hovered_media.map(|p|(p.clone(),Instant::now()));
                }
                let media_play=self.gallery.media_hover.as_ref().filter(|(_,start)|start.elapsed()>=Duration::from_millis(100)).map(|(p,_)|p.clone());
                if hovered_media.is_some() && media_play.is_none(){ui.ctx().request_repaint_after(Duration::from_millis(100));}
                self.gallery.prefab_previews.plan_visible(
                    visible
                        .iter()
                        .filter_map(|(index, _)| {
                            let path = &self.gallery.files[*index].path;
                            super::prefab_preview::supported(path).then(|| path.clone())
                        })
                        .collect(),
                    hovered.as_deref(),
                    ui.ctx(),
                );
                for (index, relative) in candidates {
                    let card = &self.gallery.files[index];
                    let rect = relative.translate(origin.to_vec2());
                    let visible = ui.is_rect_visible(rect);
                    let gif=card.path.extension().is_some_and(|e|e.eq_ignore_ascii_case("gif"));
                    let animate = visible && (gif || media_play.as_ref()==Some(&card.path));
                    let upgrade = animate
                        && self
                            .gallery
                            .thumbs
                            .get(&card.path)
                            .and_then(Option::as_ref)
                            .is_some_and(|thumbnail| thumbnail.animation.preview_only);
                    if !card.directory && (raster(&card.path)||video::supported(&card.path))
                        && (!self.gallery.thumbs.contains_key(&card.path) || upgrade)
                        && request
                            .as_ref()
                            .is_none_or(|(_, _, priority)| visible && !priority)
                    {
                        request = Some((card.path.clone(), animate, visible));
                    }
                    if !visible {
                        continue;
                    }
                    if self.gallery.thumbs.contains_key(&card.path) {
                        self.gallery.touched.insert(card.path.clone(), frame);
                    }
                    let response = ui.interact(
                        rect,
                        ui.id().with((&card.path, card.root)),
                        egui::Sense::click(),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            ui.is_enabled(),
                            card.path.file_name().unwrap_or_default().to_string_lossy(),
                        )
                    });
                    let fill = if active == Some(card.path.as_path()) {
                        ui.visuals().selection.bg_fill
                    } else if response.hovered() {
                        ui.visuals().widgets.hovered.bg_fill
                    } else {
                        ui.visuals().extreme_bg_color
                    };
                    ui.painter().rect_filled(rect, 6., fill);
                    let preview = egui::Rect::from_min_max(
                        rect.min,
                        egui::pos2(rect.right(), rect.bottom() - 30.),
                    )
                    .shrink(4.);
                    if card.directory {
                        let side=preview.width().min(preview.height())*0.55;
                        let r=egui::Rect::from_center_size(preview.center(),egui::vec2(side,side*0.72));
                        let color=ui.visuals().text_color().gamma_multiply(0.65);
                        let mut mesh=egui::Mesh::default();
                        for (x,y) in [(0.,0.),(0.45,0.),(0.45,0.15),(1.,0.15),(1.,1.),(0.,1.)] {
                            mesh.colored_vertex(r.min+egui::vec2(x*r.width(),y*r.height()),color);
                        }
                        for [a,b,c] in [[0,1,2],[0,2,5],[2,3,4],[2,4,5]] {mesh.add_triangle(a,b,c);}
                        ui.painter().add(egui::Shape::mesh(mesh));
                    } else if super::prefab_preview::supported(&card.path) {
                        let _ = self.gallery.prefab_previews.show(
                            ui,
                            &card.path,
                            &self.roots[card.root].path,
                            preview,
                        );
                    } else if let Some(Some(thumbnail)) = self.gallery.thumbs.get_mut(&card.path) {
                        thumbnail.animate(ui, frame, animate);
                        let size = thumbnail.texture.size_vec2();
                        let scale = (preview.width() / size.x).min(preview.height() / size.y);
                        ui.painter().image(
                            thumbnail.texture.id(),
                            egui::Rect::from_center_size(preview.center(), size * scale),
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                            egui::Color32::WHITE,
                        );
                    } else {
                        ui.painter().text(
                            preview.center(),
                            egui::Align2::CENTER_CENTER,
                            card.path
                                .extension()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_ascii_uppercase(),
                            egui::FontId::proportional(16.),
                            ui.visuals().weak_text_color(),
                        );
                    }
                    let filename = card
                        .path
                        .file_name()
                        .unwrap_or(card.path.as_os_str())
                        .to_string_lossy();
                    let mut job = egui::text::LayoutJob::simple(
                        filename.into_owned(),
                        egui::FontId::proportional(12.),
                        ui.visuals().text_color(),
                        (rect.width() - 8.).max(1.),
                    );
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    let galley = ui.painter().layout_job(job);
                    let label = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + 4., rect.bottom() - 26.),
                        rect.max - egui::vec2(4., 2.),
                    );
                    ui.painter()
                        .with_clip_rect(label.intersect(ui.clip_rect()))
                        .galley(label.min, galley, ui.visuals().text_color());
                    let hover = display_path(&card.path);
                    if response.on_hover_text(hover).clicked() {
                        if card.directory {
                            self.gallery.selected=Some((card.root,card.path.clone()));
                            self.gallery.reveal=self.gallery.selected.clone();
                            self.filter.clear();
                            self.gallery.media_hover=None;
                            ui.ctx().request_repaint();
                            continue;
                        }
                        open = Some((card.path.clone(), self.roots[card.root].path.clone()));
                        if let Some(parent) = card.path.parent().filter(|_| searching) {
                            self.gallery.selected = Some((card.root, parent.to_owned()));
                            self.gallery.reveal = self.gallery.selected.clone();
                        }
                    }
                }
                ui.allocate_space(egui::vec2(width, self.gallery.content_height));
            });
        self.gallery.prefab_previews.finish();
        if self.gallery.pending.is_none() {
            if let Some((path, animate, _)) = request {
                let (tx, rx) = mpsc::channel();
                self.gallery.pending = Some(rx);
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let image = thumbnail(&path, animate);
                    let _ = tx.send((path, image));
                    ctx.request_repaint();
                });
            }
        }
        open
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parent_navigation_stops_at_configured_root_not_drive_root() {
        let root=Path::new("C:/Users/test/Downloads");
        assert_eq!(parent_within_root(&root.join("a/b"),root),Some(root.join("a")));
        assert_eq!(parent_within_root(&root.join("a"),root),Some(root.to_owned()));
        assert!(parent_within_root(root,root).is_none());
        assert!(parent_within_root(Path::new("C:/Users/test"),root).is_none());
        assert!(parent_within_root(Path::new("C:/Users/test/Downloads-other/a"),root).is_none());
    }
    #[test]
    fn photoshop_cards_load_psd_and_psb_composites_without_upscaling() {
        let fixture = Fixture::new();
        for version in [1u16, 2] {
            let mut bytes = b"8BPS".to_vec();
            bytes.extend(version.to_be_bytes());
            bytes.extend([0; 6]);
            bytes.extend(3u16.to_be_bytes());
            bytes.extend(1u32.to_be_bytes());
            bytes.extend(2u32.to_be_bytes());
            bytes.extend(8u16.to_be_bytes());
            bytes.extend(3u16.to_be_bytes());
            bytes.extend([0; 8]);
            if version == 1 {
                bytes.extend(0u32.to_be_bytes());
            } else {
                bytes.extend(0u64.to_be_bytes());
            }
            bytes.extend(0u16.to_be_bytes());
            bytes.extend([255, 0, 0, 255, 10, 20]);
            let path = fixture.0.join(if version == 1 {
                "image.psd"
            } else {
                "image.PSB"
            });
            std::fs::write(&path, bytes).unwrap();
            assert!(raster(&path));
            let decoded = thumbnail(&path, false).unwrap();
            assert_eq!(decoded.frames.len(), 1);
            assert_eq!(decoded.frames[0].size, [2, 1]);
            assert_eq!(
                decoded.frames[0].pixels[0],
                egui::Color32::from_rgb(255, 0, 10)
            );
        }
    }
    #[test]
    fn hidden_gallery_pauses_gif_without_catching_up_on_return() {
        let ctx = egui::Context::default();
        let image = egui::ColorImage::filled([2, 1], egui::Color32::RED);
        let path = PathBuf::from("paused.gif");
        let mut gallery = Gallery::default();
        gallery.thumbs.insert(
            path.clone(),
            Some(Thumbnail {
                texture: ctx.load_texture(
                    "pause-test",
                    image.clone(),
                    egui::TextureOptions::LINEAR,
                ),
                animation: Decoded {
                    frames: vec![image.clone(), image],
                    delays: vec![Duration::from_millis(100); 2],
                    limited: false,
                    preview_only: false,
                },
                elapsed: Duration::from_millis(30),
                current: 0,
                last_tick: Instant::now() - Duration::from_secs(60),
                last_visible: 10,
            }),
        );
        gallery.suspend_previews();
        assert!(gallery.media_hover.is_none());
        let _ = crate::egui_compat::run_headless(&ctx, egui::RawInput::default(), |ctx| {
            crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                gallery
                    .thumbs
                    .get_mut(&path)
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .animate(ui, 11, true)
            });
        });
        assert_eq!(
            gallery.thumbs[&path].as_ref().unwrap().elapsed,
            Duration::from_millis(30)
        );
    }
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "uyv-gallery-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn scanned(path: &Path, recursive: bool) -> Vec<PathBuf> {
        let (tx, rx) = mpsc::sync_channel(4);
        let key = ListingKey {
            roots: vec![(0, path.to_owned(), "*.meta".into())],
            recursive,
        };
        let ctx = egui::Context::default();
        let worker =
            std::thread::spawn(move || scan_files(key, tx, Arc::new(AtomicBool::new(false)), ctx));
        let files = rx
            .into_iter()
            .flat_map(|batch| {
                assert_eq!(batch.errors, 0);
                batch.files.into_iter().map(|file| file.path)
            })
            .collect();
        worker.join().unwrap();
        files
    }
    #[test]
    fn listing_includes_directory_cards_and_only_recurses_when_requested() {
        let fixture = Fixture::new();
        std::fs::create_dir(fixture.0.join("nested")).unwrap();
        for file in ["a.png", "a.png.meta", "nested/b.png", "nested/b.png.meta"] {
            std::fs::write(fixture.0.join(file), []).unwrap();
        }
        let mut direct=scanned(&fixture.0,false);direct.sort();
        assert_eq!(direct, vec![fixture.0.join("a.png"),fixture.0.join("nested")]);
        let mut files = scanned(&fixture.0, true);
        files.sort();
        assert_eq!(
            files,
            vec![fixture.0.join("a.png"), fixture.0.join("nested/b.png")]
        );
    }
    #[test]
    fn folder_tree_excludes_files_and_preserves_routes_through_mixed_children() {
        let mut root = Node::new("root".into(), true);
        root.expanded = Some(true);
        let mut folder = Node::new("root/sub".into(), true);
        folder.expanded = Some(false);
        root.children = Some(vec![Node::new("root/a.png".into(), false), folder]);
        let mut rows = Vec::new();
        let mut pending = Vec::new();
        flatten_directories(
            &mut root,
            &mut vec![0],
            0,
            &egui::Context::default(),
            &mut rows,
            &mut pending,
        );
        assert_eq!(rows.len(), 2);
        assert!(matches!(&rows[1],Row::Node {route,..} if route==&vec![0,1]));
        assert!(pending.is_empty());
    }
    #[test]
    fn gif_thumbnail_decodes_frame_delays_and_supports_static_prefetch() {
        let fixture = Fixture::new();
        let path = fixture.0.join("sample.gif");
        let mut encoder =
            image::codecs::gif::GifEncoder::new(std::fs::File::create(&path).unwrap());
        for (color, delay) in [([255, 0, 0, 255], 30), ([0, 0, 255, 255], 70)] {
            encoder
                .encode_frame(image::Frame::from_parts(
                    image::RgbaImage::from_pixel(4, 2, image::Rgba(color)),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(delay, 1),
                ))
                .unwrap();
        }
        drop(encoder);
        let animation = thumbnail(&path, true).unwrap();
        assert_eq!(animation.frames.len(), 2);
        assert_eq!(
            animation.delays,
            vec![Duration::from_millis(30), Duration::from_millis(70)]
        );
        assert!(!animation.preview_only && !animation.limited);
        assert_eq!(animation.frames[0].pixels[0], egui::Color32::RED);
        assert_eq!(animation.frames[1].pixels[0], egui::Color32::BLUE);
        let preview = thumbnail(&path, false).unwrap();
        assert_eq!(preview.frames.len(), 1);
        assert!(preview.preview_only);
    }
    #[test]
    fn previous_folder_config_defaults_recursive_browsing_to_off() {
        let config: SavedBrowser =
            serde_json::from_str(r#"{"roots":[],"thumbnails":true}"#).unwrap();
        assert!(config.thumbnails);
        assert!(!config.include_subdirectories);
    }
}
