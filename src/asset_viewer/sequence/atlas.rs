use super::super::sequence_tpsheet::AlphaHandling;
use super::{Sprite, decode};
use crate::localization::tr;
use eframe::egui;
use image::{GenericImageView, RgbaImage};
use std::sync::mpsc;
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use crate::asset_viewer::alpha_bleed;
mod maxrects;
#[cfg(test)]
mod concave_tests;

pub(super) const MAX_SPRITES: usize = 4096;
pub(super) mod polygon;

pub(super) fn channel_button(ui: &mut egui::Ui, alpha: &mut bool) {
    let label = if *alpha { "A" } else { "RGBA" };
    if ui
        .add(egui::Button::new(label).min_size(egui::vec2(42., ui.spacing().interact_size.y)))
        .on_hover_text(tr("切换 RGBA / A 预览"))
        .clicked()
    {
        *alpha = !*alpha;
        ui.ctx().request_repaint();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Algorithm {
    Auto,
    ShortSide,
    Area,
    BottomLeft,
    Fast,
    Polygon,
}

impl Algorithm {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Auto => "MaxRects 自动择优",
            Self::ShortSide => "MaxRects 短边优先",
            Self::Area => "MaxRects 面积优先",
            Self::BottomLeft => "MaxRects 左下优先",
            Self::Fast => "快速矩形排布",
            Self::Polygon => "Polygon 轮廓排布",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct Options {
    pub algorithm: Algorithm,
    pub allow_concave: bool,
    #[serde(default = "legacy_vertex_limit")]
    pub max_vertices: usize,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub spacing: u32,
    pub edge_padding: u32,
    pub clear_transparent_rgb: bool,
    #[serde(default)] // An omitted field in an older project means no bleed.
    pub alpha_bleed: bool,
    pub premultiply_alpha: bool,
    pub trim: bool,
    #[serde(default)] // Projects saved without this field predate default four-pixel alignment.
    pub multiple_of_four: bool,
    pub square: bool,
    pub power_of_two: bool,
}

// Projects that omitted the field originally used 16. New projects persist their own value.
fn legacy_vertex_limit() -> usize { 16 }

impl Default for Options {
    fn default() -> Self {
        Self {
            algorithm: Algorithm::Auto,
            allow_concave: false,
            max_vertices: 8,
            min_width: 16,
            min_height: 16,
            max_width: 1024,
            max_height: 1024,
            spacing: 2,
            edge_padding: 2,
            clear_transparent_rgb: false,
            alpha_bleed: true,
            premultiply_alpha: false,
            trim: false,
            multiple_of_four: true,
            square: false,
            power_of_two: false,
        }
    }
}

impl Options {
    pub(super) fn controls(&mut self, ui: &mut eframe::egui::Ui) {
        use eframe::egui;
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("排布算法"));
            egui::ComboBox::from_id_salt("atlas_algorithm")
                .selected_text(tr(self.algorithm.label()))
                .show_ui(ui, |ui| {
                    for alg in [
                        Algorithm::Auto,
                        Algorithm::ShortSide,
                        Algorithm::Area,
                        Algorithm::BottomLeft,
                        Algorithm::Fast,
                        Algorithm::Polygon,
                    ] {
                        ui.selectable_value(&mut self.algorithm, alg, tr(alg.label()));
                    }
                });
        });
        if self.algorithm == Algorithm::Polygon {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("每个精灵最大顶点数"));
                ui.add(egui::DragValue::new(&mut self.max_vertices).range(4..=64));
                ui.checkbox(&mut self.allow_concave, tr("启用凹多边形"));
            });
        }
        egui::Grid::new("atlas_dimensions")
            .num_columns(3)
            .show(ui, |ui| {
                dimension_row(ui, "最小宽", &mut self.min_width, 1..=self.max_width, 1);
                dimension_row(ui, "最小高", &mut self.min_height, 1..=self.max_height, 1);
                dimension_row(
                    ui,
                    "最大宽",
                    &mut self.max_width,
                    self.min_width..=4096,
                    256,
                );
                dimension_row(
                    ui,
                    "最大高",
                    &mut self.max_height,
                    self.min_height..=4096,
                    256,
                );
            });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.power_of_two, tr("2 的幂"));
            ui.checkbox(&mut self.multiple_of_four, tr("4 的倍数"));
            ui.checkbox(&mut self.square, tr("正方形"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("图块间距"));
            ui.add(
                egui::DragValue::new(&mut self.spacing)
                    .range(0..=64)
                    .suffix(" px"),
            );
            ui.label(tr("边缘扩展"));
            ui.add(
                egui::DragValue::new(&mut self.edge_padding)
                    .range(0..=16)
                    .suffix(" px"),
            );
        });
        ui.horizontal_wrapped(|ui| {
            let mut mode = self.alpha_handling();
            for (option, label, hint) in [
                (AlphaHandling::Premultiply, "预乘 Alpha", "导出时将 RGB 乘以 Alpha，仅供读取预乘贴图的材质使用。"),
                (AlphaHandling::ReduceBorderArtifacts, "减少边缘色晕（Alpha Bleed）", "从可见边缘逐圈扩色，每个透明像素取周围八个方向中已填色像素的平均 RGB，直到填满整张图集。Alpha 保持为 0。"),
                (AlphaHandling::Clear, "清除透明像素 RGB", "合成图集时跳过 Alpha 为 0 的源像素，保留半透明像素。双线性过滤直通 Alpha 贴图时，边缘可能变暗。"),
            ] {
                let mut selected = mode == option;
                if ui.checkbox(&mut selected, tr(label)).on_hover_text(tr(hint)).changed() {
                    mode = if selected { option } else { AlphaHandling::Keep };
                }
            }
            self.premultiply_alpha = mode == AlphaHandling::Premultiply;
            self.alpha_bleed = mode == AlphaHandling::ReduceBorderArtifacts;
            self.clear_transparent_rgb = mode == AlphaHandling::Clear;
        });
        ui.checkbox(&mut self.trim, tr("裁去透明边缘"));
    }

    pub(super) fn for_preview(self) -> Self {
        Self {
            clear_transparent_rgb: false,
            alpha_bleed: false,
            premultiply_alpha: false,
            ..self
        }
    }

    pub(super) fn alpha_handling(self) -> AlphaHandling {
        if self.premultiply_alpha {
            AlphaHandling::Premultiply
        } else if self.alpha_bleed {
            AlphaHandling::ReduceBorderArtifacts
        } else if self.clear_transparent_rgb {
            AlphaHandling::Clear
        } else {
            AlphaHandling::Keep
        }
    }

    pub(super) fn valid_dimensions(self) -> bool {
        (1..=4096).contains(&self.max_width)
            && (1..=4096).contains(&self.max_height)
            && (1..=self.max_width).contains(&self.min_width)
            && (1..=self.max_height).contains(&self.min_height)
    }

    fn output_size(self, w: u32, h: u32) -> Option<(u32, u32)> {
        let (w, h) = (w.max(self.min_width), h.max(self.min_height));
        let align = |size: u32| {
            let size = if self.multiple_of_four {
                size.next_multiple_of(4)
            } else {
                size
            };
            if self.power_of_two {
                size.next_power_of_two()
            } else {
                size
            }
        };
        let (w, h) = if self.square {
            let side = align(w.max(h));
            (side, side)
        } else {
            (align(w), align(h))
        };
        (w <= self.max_width && h <= self.max_height).then_some((w, h))
    }

    // Restrict candidate placements before scoring them, so padding can never
    // push a chosen layout past the page width or height.
    fn packing_limits(mut self) -> Self {
        let limit = |value: u32| {
            let value = if self.power_of_two {
                1 << value.ilog2()
            } else {
                value
            };
            if self.multiple_of_four {
                value / 4 * 4
            } else {
                value
            }
        };
        let (w, h) = (limit(self.max_width), limit(self.max_height));
        (self.max_width, self.max_height) = if self.square {
            let side = w.min(h);
            (side, side)
        } else {
            (w, h)
        };
        self
    }
}

fn dimension_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    first_preset: u32,
) {
    ui.label(tr(label));
    egui::ComboBox::from_id_salt(label)
        .width(82.)
        .selected_text(format!("{value} px"))
        .show_ui(ui, |ui| {
            for pixels in (0..=12).map(|exponent| 1 << exponent) {
                if pixels >= first_preset && range.contains(&pixels) {
                    ui.selectable_value(value, pixels, format!("{pixels} px"));
                }
            }
        });
    ui.add(
        egui::Slider::new(value, range)
            .logarithmic(true)
            .show_value(false),
    );
    ui.end_row();
}

pub(super) fn vertex_override_ui(
    ui: &mut egui::Ui,
    file: &Path,
    default: usize,
    limits: &mut BTreeMap<PathBuf, usize>,
) {
    ui.horizontal_wrapped(|ui| {
        let mut custom = limits.contains_key(file);
        if ui.checkbox(&mut custom, tr("单独设置当前精灵")).changed() {
            if custom {
                limits.insert(file.to_owned(), default);
            } else {
                limits.remove(file);
            }
        }
        if let Some(value) = limits.get_mut(file) {
            ui.add(egui::DragValue::new(value).range(4..=64));
            ui.label(file.file_name().unwrap_or_default().to_string_lossy());
        }
    });
}

// A polygon's atlas rectangle can contain parts of other sprites. Preview the selected
// source crop independently so those neighbours never appear in its individual preview.
#[derive(Default)]
pub(super) struct Inspector {
    key: Option<(String, usize)>,
    pending: Option<mpsc::Receiver<Result<RgbaImage, String>>>,
    image: Option<Result<super::super::CanvasTexture, String>>,
}

impl Inspector {
    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        preview_key: &str,
        index: usize,
        path: &Path,
        sprite: &Sprite,
        alpha: bool,
        background: &super::super::ImageBackground,
        color: Option<[u8; 3]>,
    ) {
        ui.separator();
        ui.label(path.file_name().unwrap_or_default().to_string_lossy());
        let [_, _, w, h] = sprite.rect;
        let vertices = if sprite.vertices.is_empty() {
            4
        } else {
            sprite.vertices.len()
        };
        ui.label(format!("{w} × {h} px · {}: {vertices}", tr("顶点数")));
        let current = self
            .key
            .as_ref()
            .is_some_and(|(k, i)| k == preview_key && *i == index);
        if let Some(rx) = &self.pending {
            let result = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(tr("图片处理任务中断，请重试。").into()))
                }
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                self.pending = None;
                if current {
                    self.image = Some(result.map(|img| {
                        let pixels = img
                            .pixels()
                            .map(|p| super::super::preview_color(p.0))
                            .collect();
                        super::super::CanvasTexture::new(egui::ColorImage {
                            size: [img.width() as usize, img.height() as usize],
                            pixels,
                        })
                    }));
                }
            }
        }
        if !current && self.pending.is_none() {
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            self.key = Some((preview_key.to_owned(), index));
            self.image = None;
            let file = path.to_owned();
            let [x, y] = sprite.crop_origin;
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let result = decode(&file).and_then(|img| {
                    if x + w > img.width() || y + h > img.height() {
                        return Err(tr("图片尺寸已改变，请重试。").into());
                    }
                    let crop = image::imageops::crop_imm(&img, x, y, w, h).to_image();
                    Ok(super::super::bounded_preview(&crop, 2048).into_owned())
                });
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        }
        if self.pending.is_some() {
            ui.spinner();
            return;
        }
        match &self.image {
            Some(Ok(image)) => {
                let (canvas, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 240.),
                    egui::Sense::hover(),
                );
                let scale = (canvas.width() / w as f32).min(canvas.height() / h as f32);
                let rect = egui::Rect::from_center_size(
                    canvas.center(),
                    egui::vec2(w as f32, h as f32) * scale,
                );
                super::super::seamless::checker_background(
                    ui.painter(),
                    rect,
                    rect.min,
                    egui::Vec2::splat(scale),
                    background,
                    color,
                );
                let texture = if alpha { image.alpha_view() } else { image };
                texture.paint(ui.painter(), rect);
            }
            Some(Err(error)) => {
                ui.label(error);
            }
            None => {}
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

fn visible_rect(image: &RgbaImage) -> Rect {
    let (mut left, mut top) = image.dimensions();
    let (mut right, mut bottom) = (0, 0);
    for (x, y, pixel) in image.enumerate_pixels() {
        if pixel[3] > 0 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if right == 0 {
        return Rect {
            x: image.width() / 2,
            y: image.height() / 2,
            w: 1,
            h: 1,
        };
    }
    Rect {
        x: left,
        y: top,
        w: right - left,
        h: bottom - top,
    }
}

// Place large rectangles first and split each remaining space into two disjoint rectangles.
// Keep the output indexed by input order for filenames, hit testing and Unity metadata.
fn pack(
    sizes: &[(u32, u32)],
    order: &[usize],
    width: u32,
    options: Options,
) -> Option<((u32, u32), Vec<(u32, u32)>)> {
    let gap = options.spacing;
    let mut free = vec![Rect {
        x: 0,
        y: 0,
        w: width + gap,
        h: options.max_height + gap,
    }];
    let mut positions = vec![(0, 0); sizes.len()];
    let (mut used_w, mut used_h) = (0, 0);
    for &index in order {
        let (w, h) = sizes[index];
        let (sw, sh) = (w + gap, h + gap);
        let slot = free
            .iter()
            .enumerate()
            .filter(|(_, r)| r.w >= sw && r.h >= sh)
            .min_by_key(|(_, r)| ((r.w - sw).min(r.h - sh), r.y, r.x))?
            .0;
        let r = free.swap_remove(slot);
        let (dw, dh) = (r.w - sw, r.h - sh);
        let wide = dw > dh;
        if dw > 0 {
            free.push(Rect {
                x: r.x + sw,
                y: r.y,
                w: dw,
                h: if wide { r.h } else { sh },
            });
        }
        if dh > 0 {
            free.push(Rect {
                x: r.x,
                y: r.y + sh,
                w: if wide { sw } else { r.w },
                h: dh,
            });
        }
        positions[index] = (r.x, r.y);
        used_w = used_w.max(r.x + w);
        used_h = used_h.max(r.y + h);
    }
    options
        .output_size(used_w, used_h)
        .map(|size| (size, positions))
}

fn layout(
    sizes: &[(u32, u32)],
    profiles: &[polygon::Profile],
    options: Options,
) -> Result<((u32, u32), Vec<(u32, u32)>), String> {
    let too_large = || tr("图片无法装入单张图集，请调整最大宽高、尺寸规则或素材数量。").to_owned();
    if sizes.is_empty() {
        return Err(tr("请先添加图片。").into());
    }
    if !options.valid_dimensions() || options.spacing > 64 || options.edge_padding > 16 {
        return Err(too_large());
    }
    let options = options.packing_limits();
    if options.output_size(1, 1).is_none()
        || sizes
            .iter()
            .any(|&(w, h)| w == 0 || h == 0 || w > options.max_width || h > options.max_height)
    {
        return Err(too_large());
    }
    let area: u64 = if options.algorithm == Algorithm::Polygon {
        profiles.iter().map(polygon::Profile::area).sum()
    } else {
        sizes
            .iter()
            .map(|&(w, h)| u64::from(w) * u64::from(h))
            .sum()
    };
    if area > u64::from(options.max_width) * u64::from(options.max_height) {
        return Err(too_large());
    }
    let mut order: Vec<_> = (0..sizes.len()).collect();
    order.sort_by_cached_key(|&i| {
        let (w, h) = sizes[i];
        let mesh_area = if options.algorithm == Algorithm::Polygon && options.allow_concave {
            profiles[i].area()
        } else { 0 };
        Reverse((w.max(h), w * h, h, mesh_area))
    });
    let mut reverse_order = order.clone();
    reverse_order.reverse();
    let widest = sizes.iter().map(|s| s.0).max().unwrap();
    let tallest = sizes.iter().map(|s| s.1).max().unwrap();
    let square = ((area as f64).sqrt().ceil() as u32).clamp(widest, options.max_width);
    let mut widths = vec![widest, square, options.max_width];
    let mut width = widest.next_power_of_two();
    while width < options.max_width {
        widths.push(width);
        width *= 2;
    }
    widths.sort_unstable();
    widths.dedup();
    let algorithms: &[Algorithm] = if options.algorithm == Algorithm::Auto {
        &[Algorithm::ShortSide, Algorithm::Area, Algorithm::BottomLeft]
    } else {
        std::slice::from_ref(&options.algorithm)
    };
    let mut best = None;
    let mut best_score = (u32::MAX, u32::MAX, u32::MAX);
    for width in widths {
        if area > u64::from(width) * u64::from(options.max_height) {
            continue;
        }
        for &algorithm in algorithms {
            let candidate = match algorithm {
                Algorithm::Fast => pack(sizes, &order, width, options),
                Algorithm::Polygon => {
                    let min_height = tallest.max(options.min_height).max(area.div_ceil(u64::from(width)) as u32);
                    polygon::pack(sizes, profiles, [&order, &reverse_order], width, min_height, options)
                }
                _ => maxrects::pack(sizes, &order, width, options, algorithm),
            };
            if let Some(((w, h), positions)) = candidate {
                let score = (w * h, w.abs_diff(h), h);
                if score < best_score {
                    best_score = score;
                    best = Some(((w, h), positions));
                }
            }
        }
    }
    best.ok_or_else(too_large)
}

// Polygon packing can place several source rectangles over the same atlas pixels.
// Copy the full crop. In overlaps, visible samples and each mesh's own transparent
// pixels take precedence over hidden colors in another sprite's outer rectangle.
fn place_polygon_sprite(
    sheet: &mut RgbaImage,
    priorities: &mut [u8],
    at: (u32, u32),
    frame: &RgbaImage,
    crop: Rect,
    vertices: &[[u32; 2]],
) {
    let profile = polygon::Profile::from_outline(vertices, crop.w);
    let mut in_mesh = vec![false; crop.w as usize];
    for y in 0..crop.h {
        in_mesh.fill(false);
        for range in profile.row(y) {
            in_mesh[range.start as usize..range.end as usize].fill(true);
        }
        let row = ((at.1 + y) * sheet.width() + at.0) as usize;
        for (x, &inside) in in_mesh.iter().enumerate() {
            let pixel = frame[(crop.x + x as u32, crop.y + y)];
            let priority = if pixel[3] != 0 {
                3
            } else if inside {
                2
            } else {
                u8::from(pixel.0 != [0; 4])
            };
            if priority > priorities[row + x] {
                sheet[(at.0 + x as u32, at.1 + y)] = pixel;
                priorities[row + x] = priority;
            }
        }
    }
}

pub(super) fn render(
    files: &[PathBuf],
    options: Options,
    vertex_limits: &BTreeMap<PathBuf, usize>,
) -> Result<(RgbaImage, Vec<Sprite>), String> {
    if files.len() > MAX_SPRITES {
        return Err(tr("单张图集最多支持 4096 张图片。").into());
    }
    let mut sources = Vec::with_capacity(files.len());
    let mut sizes = Vec::with_capacity(files.len());
    let mut profiles = Vec::new();
    for file in files {
        let (size, crop, vertices) = if options.trim || options.algorithm == Algorithm::Polygon {
            let frame = decode(file)?;
            let crop = if options.trim {
                visible_rect(&frame)
            } else {
                Rect {
                    x: 0,
                    y: 0,
                    w: frame.width(),
                    h: frame.height(),
                }
            };
            if crop.w > options.max_width || crop.h > options.max_height {
                return Err(format!(
                    "{}: {}",
                    file.display(),
                    tr("图片无法装入单张图集，请调整最大宽高、尺寸规则或素材数量。")
                ));
            }
            let vertices = if options.algorithm == Algorithm::Polygon {
                let limit = vertex_limits
                    .get(file)
                    .copied()
                    .unwrap_or(options.max_vertices)
                    .clamp(4, 64);
                let vertices = polygon::outline(&frame, crop, limit, options.allow_concave);
                profiles.push(polygon::Profile::from_outline(&vertices, crop.w).padded(options.edge_padding));
                vertices
            } else {
                Vec::new()
            };
            (frame.dimensions(), crop, vertices)
        } else {
            let (w, h) =
                image::image_dimensions(file).map_err(|e| format!("{}: {e}", file.display()))?;
            ((w, h), Rect { x: 0, y: 0, w, h }, Vec::new())
        };
        let edge = options.edge_padding * 2;
        sizes.push((crop.w.saturating_add(edge), crop.h.saturating_add(edge)));
        sources.push((size, crop, vertices));
    }
    let ((width, height), positions) = layout(&sizes, &profiles, options)?;
    let mut sheet = RgbaImage::new(width, height);
    let mut priorities = if options.algorithm == Algorithm::Polygon && !options.clear_transparent_rgb {
        vec![0; (width * height) as usize]
    } else {
        Vec::new()
    };
    let mut sprites = Vec::with_capacity(files.len());
    for (i, (file, (size, crop, vertices))) in files.iter().zip(sources).enumerate() {
        let frame = decode(file)?;
        if frame.dimensions() != size {
            return Err(format!(
                "{}: {}",
                file.display(),
                tr("图片尺寸已改变，请重试。")
            ));
        }
        let (left, top) = positions[i];
        let edge = options.edge_padding;
        let at = (left + edge, top + edge);
        let view = image::imageops::crop_imm(&frame, crop.x, crop.y, crop.w, crop.h);
        if options.clear_transparent_rgb {
            for (x, y, pixel) in view.pixels().filter(|(_, _, pixel)| pixel[3] != 0) {
                sheet[(at.0 + x, at.1 + y)] = pixel;
            }
        } else if vertices.is_empty() {
            image::imageops::replace(&mut sheet, &*view, at.0.into(), at.1.into());
        } else {
            place_polygon_sprite(&mut sheet, &mut priorities, at, &frame, crop, &vertices);
        }
        let pivot = [
            (f64::from(size.0) * 0.5 - f64::from(crop.x)) / f64::from(crop.w),
            1.0 - (f64::from(size.1) * 0.5 - f64::from(crop.y)) / f64::from(crop.h),
        ];
        sprites.push(Sprite {
            rect: [left + edge, top + edge, crop.w, crop.h],
            source_size: size,
            crop_origin: [crop.x, crop.y],
            pivot,
            vertices,
        });
    }
    drop(priorities);
    if options.alpha_bleed {
        alpha_bleed::apply(&mut sheet);
    } else if options.premultiply_alpha {
        for pixel in sheet.pixels_mut() {
            pixel.0 = crate::asset_viewer::premultiply_rgba(pixel.0);
        }
    }
    Ok((sheet, sprites))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_rules_pad_without_exceeding_either_axis_for_all_packers() {
        let defaults = Options::default();
        assert_eq!((defaults.max_width, defaults.max_height), (1024, 1024));
        assert_eq!((defaults.min_width, defaults.min_height), (16, 16));
        assert!(!defaults.premultiply_alpha && !defaults.clear_transparent_rgb);
        assert!(defaults.multiple_of_four && !defaults.square && !defaults.power_of_two);
        for algorithm in [
            Algorithm::Auto,
            Algorithm::ShortSide,
            Algorithm::Area,
            Algorithm::BottomLeft,
            Algorithm::Fast,
            Algorithm::Polygon,
        ] {
            let opts = Options {
                algorithm,
                max_width: 512,
                max_height: 1024,
                spacing: 0,
                ..defaults
            };
            let rectangle = |w, h| polygon::Profile::from_outline(&[[0, 0], [w, 0], [w, h], [0, h]], w);
            let profiles = [rectangle(164, 378)];
            for (square, multiple_of_four, power_of_two, size) in [
                (false, false, false, (164, 378)),
                (false, true, false, (164, 380)),
                (true, false, false, (378, 378)),
                (true, true, false, (380, 380)),
                (false, false, true, (256, 512)),
                (false, true, true, (256, 512)),
                (true, false, true, (512, 512)),
                (true, true, true, (512, 512)),
            ] {
                let (actual, points) = layout(
                    &[(164, 378)],
                    &profiles,
                    Options {
                        square,
                        multiple_of_four,
                        power_of_two,
                        ..opts
                    },
                )
                .unwrap();
                assert_eq!(actual, size);
                assert!(points[0].0 + 164 <= size.0 && points[0].1 + 378 <= size.1);
            }
            let small = Options {
                min_width: 17,
                min_height: 25,
                square: true,
                multiple_of_four: true,
                ..opts
            };
            assert_eq!(
                layout(&[(2, 3)], &[rectangle(2, 3)], small).unwrap().0,
                (28, 28)
            );
            assert!(
                layout(
                    &[(2, 3)],
                    &[rectangle(2, 3)],
                    Options {
                        max_width: 26,
                        ..small
                    }
                )
                .is_err()
            );
            let narrow = Options {
                max_width: 256,
                max_height: 512,
                ..opts
            };
            assert!(layout(&[(164, 378)], &profiles, narrow).is_ok());
            assert!(
                layout(
                    &[(164, 378)],
                    &profiles,
                    Options {
                        square: true,
                        ..narrow
                    }
                )
                .is_err()
            );
            assert!(
                layout(
                    &[(164, 378)],
                    &profiles,
                    Options {
                        max_width: 512,
                        max_height: 256,
                        ..opts
                    }
                )
                .is_err()
            );
            assert!(
                layout(
                    &[(164, 378)],
                    &profiles,
                    Options {
                        max_width: 512,
                        max_height: 379,
                        multiple_of_four: true,
                        ..opts
                    }
                )
                .is_err()
            );
        }
    }

    #[test]
    fn vertex_caps_keep_complete_pixel_squares_on_complex_outlines() {
        let img = RgbaImage::from_fn(96, 96, |x, y| {
            let distance = (x as f32 - 47.3).powi(2) + (y as f32 - 42.7).powi(2);
            image::Rgba([30, 80, 60, if distance < 39. * 39. { 1 } else { 0 }])
        });
        let crop = Rect {
            x: 0,
            y: 0,
            w: 96,
            h: 96,
        };
        let mut counts = Vec::new();
        for limit in [4, 8, 16, 64] {
            let vertices = polygon::outline(&img, crop, limit, true);
            counts.push(vertices.len());
            assert!((3..=limit).contains(&vertices.len()));
            for (x, y, _) in img.enumerate_pixels().filter(|(_, _, p)| p[3] > 0) {
                for (ox, oy) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    assert!(polygon::contains(
                        &vertices,
                        [(x + ox) as f32, (y + oy) as f32]
                    ));
                }
            }
        }
        assert!(counts[0] < counts[3]);
    }

    #[test]
    fn rectangle_algorithms_keep_order_spacing_and_pixel_limits() {
        let sizes = [(13, 8), (6, 7), (9, 3), (4, 12), (1, 1), (3, 7)];
        for algorithm in [
            Algorithm::Fast,
            Algorithm::ShortSide,
            Algorithm::Area,
            Algorithm::BottomLeft,
            Algorithm::Auto,
        ] {
            let options = Options {
                algorithm,
                max_width: 64,
                max_height: 64,
                spacing: 2,
                power_of_two: true,
                ..Default::default()
            };
            let ((w, h), places) = layout(&sizes, &[], options).unwrap();
            assert!(w.is_power_of_two() && h.is_power_of_two());
            assert_eq!(
                layout(&sizes, &[], options).unwrap(),
                ((w, h), places.clone())
            );
            for (i, (&(x, y), &(a, b))) in places.iter().zip(&sizes).enumerate() {
                assert!(x + a <= w && y + b <= h);
                for j in 0..i {
                    let (u, v) = places[j];
                    let (c, d) = sizes[j];
                    assert!(x + a + 2 <= u || u + c + 2 <= x || y + b + 2 <= v || v + d + 2 <= y);
                }
            }
            assert!(layout(&[(65, 1)], &[], options).is_err());
        }
    }

    #[test]
    fn polygon_packs_overlapping_bounds_without_overwriting_either_sprite() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("uyv-atlas-{}-{unique}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let files = [dir.join("upper.png"), dir.join("lower.png")];
        // Two complementary triangles with ample transparent space between their diagonal edges.
        for (i, file) in files.iter().enumerate() {
            let img = RgbaImage::from_fn(16, 16, |x, y| {
                if i == 0 && x + y < 14 {
                    image::Rgba([255, 0, 0, 255])
                } else if i == 1 && x + y >= 17 {
                    image::Rgba([0, 255, 0, 1])
                } else {
                    image::Rgba([10 + i as u8, 45, 70, 0])
                }
            });
            img.save(file).unwrap();
        }
        let opts = Options {
            algorithm: Algorithm::Polygon,
            max_width: 16,
            max_height: 16,
            spacing: 0,
            edge_padding: 0,
            alpha_bleed: true,
            ..Default::default()
        };
        let limits = BTreeMap::from([(files[1].clone(), 8)]);
        let (sheet, sprites) = render(&files, opts, &limits).unwrap();
        assert_eq!(sheet.dimensions(), (16, 16));
        let (keep, keep_sprites) = render(&files, opts.for_preview(), &limits).unwrap();
        let (clear, clear_sprites) = render(
            &files, Options { clear_transparent_rgb: true, ..opts.for_preview() }, &limits
        ).unwrap();
        assert_eq!(sprites, keep_sprites);
        assert_eq!(sprites, clear_sprites);
        for (i, s) in sprites.iter().enumerate() {
            assert!(s.vertices.len() <= *limits.get(&files[i]).unwrap_or(&opts.max_vertices));
            for (x, y, p) in decode(&files[i])
                .unwrap()
                .enumerate_pixels()
                .filter(|(_, _, p)| p[3] > 0)
            {
                assert!(polygon::contains(
                    &s.vertices,
                    [x as f32 + 0.5, y as f32 + 0.5]
                ));
                let point = (s.rect[0] + x, s.rect[1] + y);
                assert_eq!(sheet[point], *p);
                assert_eq!(keep[point], *p);
                assert_eq!(clear[point], *p);
            }
        }
        let data = super::super::super::sequence_tpsheet::encode(
            Path::new("atlas.png"),
            sheet.dimensions(),
            &files,
            &sprites,
            super::super::super::sequence_tpsheet::AlphaHandling::Keep,
        )
        .unwrap();
        for (line, sprite) in data
            .lines()
            .filter(|l| l.starts_with("upper;") || l.starts_with("lower;"))
            .zip(&sprites)
        {
            let fields: Vec<_> = line.split(';').collect();
            let n = sprite.vertices.len();
            assert_eq!(fields[11].parse::<usize>().unwrap(), n);
            assert_eq!(fields[12 + n * 2].parse::<usize>().unwrap(), n - 2);
            assert_eq!(fields.len(), 13 + 2 * n + 3 * (n - 2));
            for (i, v) in sprite.vertices.iter().enumerate() {
                assert_eq!(fields[12 + i * 2].parse::<u32>().unwrap(), v[0]);
                assert_eq!(
                    fields[13 + i * 2].parse::<u32>().unwrap(),
                    sprite.rect[3] - v[1]
                );
            }
        }
        for f in files {
            std::fs::remove_file(f).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn polygon_exports_full_source_rectangles_and_bleeds_across_the_entire_page() {
        let path = std::env::temp_dir().join(format!("uyatlas-page-bleed-{}.png", std::process::id()));
        let output = path.with_extension("export.png");
        let source = RgbaImage::from_fn(7, 7, |x, y| {
            let alpha = match x.abs_diff(3) + y.abs_diff(3) {
                0 => 255,
                1 => 127,
                2 => 1,
                _ => 0,
            };
            image::Rgba([30 + x as u8, 70 + y as u8, 125, alpha])
        });
        source.save(&path).unwrap();
        let files = std::slice::from_ref(&path);
        for trim in [false, true] {
            let options = Options { algorithm: Algorithm::Polygon, trim, alpha_bleed: false, ..Default::default() };
            let (plain, sprites) = render(files, options, &BTreeMap::new()).unwrap();
            super::super::save(&plain, &output).unwrap();
            assert_eq!(decode(&output).unwrap(), plain);
            let [left, top, width, height] = sprites[0].rect;
            let [cx, cy] = sprites[0].crop_origin;
            for y in 0..height {
                for x in 0..width {
                    assert_eq!(plain[(left + x, top + y)], source[(cx + x, cy + y)]);
                }
            }
            let (bleed, mesh) = render(files, Options { alpha_bleed: true, ..options }, &BTreeMap::new()).unwrap();
            assert_eq!(sprites, mesh);
            super::super::save(&bleed, &output).unwrap();
            let reopened = decode(&output).unwrap();
            for (x, y, p) in reopened.enumerate_pixels() {
                let before = plain[(x, y)];
                assert_eq!(p[3], before[3]);
                if before[3] != 0 {
                    assert_eq!(*p, before);
                } else {
                    // All visible pixels share this blue value, including faint edge pixels.
                    assert_eq!(p[2], 125, "unfilled transparent pixel at ({x}, {y})");
                    assert!((30..=36).contains(&p[0]) && (70..=76).contains(&p[1]));
                }
            }
            let (clear, mesh) = render(files, Options { clear_transparent_rgb: true, ..options }, &BTreeMap::new()).unwrap();
            assert_eq!(sprites, mesh);
            super::super::save(&clear, &output).unwrap();
            let mut later = decode(&output).unwrap();
            for (original, cleared) in plain.pixels().zip(later.pixels()) {
                assert_eq!(cleared.0, if original[3] == 0 { [0; 4] } else { original.0 });
            }
            alpha_bleed::apply(&mut later);
            assert_eq!(later, reopened);
        }
        std::fs::remove_file(output).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn bleed_fills_both_halves_of_the_gutter_with_the_adjacent_sprite_color() {
        let dir = std::env::temp_dir().join(format!("uyatlas-bleed-gutter-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let files = [dir.join("red.png"), dir.join("blue.png")];
        let colors = [[230, 40, 15, 255], [12, 70, 241, 127]];
        for (path, rgba) in files.iter().zip(colors) {
            RgbaImage::from_pixel(2, 2, image::Rgba(rgba)).save(path).unwrap();
        }
        for algorithm in [Algorithm::Auto, Algorithm::Fast, Algorithm::Polygon] {
            for axis in [0, 1] {
                let options = Options {
                    algorithm,
                    edge_padding: 2,
                    spacing: 2,
                    min_width: 1,
                    min_height: 1,
                    max_width: if axis == 0 { 14 } else { 6 },
                    max_height: if axis == 1 { 14 } else { 6 },
                    multiple_of_four: false,
                    alpha_bleed: true,
                    ..Default::default()
                };
                let (plain, bounds) = render(&files, options.for_preview(), &BTreeMap::new()).unwrap();
                let (bleed, sprites) = render(&files, options, &BTreeMap::new()).unwrap();
                assert_eq!(bounds, sprites);
                assert_eq!(plain.dimensions(), bleed.dimensions());
                let first = usize::from(sprites[0].rect[axis] > sprites[1].rect[axis]);
                let last = 1 - first;
                let rect = sprites[first].rect;
                let gap = rect[axis] + rect[axis + 2] + options.edge_padding;
                assert_eq!(sprites[last].rect[axis] - options.edge_padding, gap + 2);
                for (offset, donor) in [first, last].into_iter().enumerate() {
                    let mut at = [rect[0], rect[1]];
                    at[axis] = gap + offset as u32;
                    let xy = (at[0], at[1]);
                    let [r, g, b, _] = colors[donor];
                    assert_eq!(plain[xy].0, [0; 4]);
                    assert_eq!(bleed[xy].0, [r, g, b, 0]);
                }
                for (original, extended) in plain.pixels().zip(bleed.pixels()) {
                    assert_eq!(original[3], extended[3]);
                    if original[3] != 0 { assert_eq!(original, extended); }
                }
            }
        }
        for path in files { std::fs::remove_file(path).unwrap(); }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn exported_padding_is_transparent_and_alpha_bleed_only_changes_hidden_rgb() {
        use super::super::super::sequence_tpsheet::{self, AlphaHandling};
        let path = std::env::temp_dir().join(format!("uyv-atlas-trim-{}.png", std::process::id()));
        let exported = path.with_extension("out.png");
        let mut img = RgbaImage::from_pixel(12, 10, image::Rgba([99, 55, 77, 0]));
        for (x, y, rgba) in [
            (5, 2, [210, 20, 50, 17]),
            (4, 3, [31, 96, 50, 255]),
            (6, 3, [10, 20, 200, 80]),
            (5, 5, [99, 60, 13, 1]),
        ] {
            img[(x, y)] = image::Rgba(rgba);
        }
        img.save(&path).unwrap();
        let files = std::slice::from_ref(&path);
        let defaults = Options::default();
        assert_eq!(
            (
                defaults.spacing,
                defaults.edge_padding,
                defaults.alpha_bleed
            ),
            (2, 2, true)
        );
        for algorithm in [Algorithm::Auto, Algorithm::Polygon] {
            let options = Options {
                trim: true,
                algorithm,
                alpha_bleed: true,
                min_width: 1,
                min_height: 1,
                ..defaults
            };
            let (plain, bounds) = render(files, options.for_preview(), &BTreeMap::new()).unwrap();
            let (bleed, sprites) = render(files, options, &BTreeMap::new()).unwrap();
            super::super::save(&bleed, &exported).unwrap();
            let decoded = decode(&exported).unwrap();
            assert_eq!(decoded, bleed);
            assert_eq!(sprites[0].rect, [2, 2, 3, 4]);
            assert_eq!(sprites[0].pivot, [2.0 / 3.0, 0.25]);
            assert_eq!(bleed.dimensions(), (8, 8));
            for (x, y, p) in plain.enumerate_pixels() {
                let expected_alpha = if (2..5).contains(&x) && (2..6).contains(&y) {
                    img[(x + 2, y)][3]
                } else {
                    0
                };
                assert_eq!(p[3], expected_alpha);
                assert_eq!(bleed[(x, y)][3], expected_alpha);
                if expected_alpha > 0 {
                    assert_eq!(bleed[(x, y)], img[(x + 2, y)]);
                }
            }
            // Diagonal padding has one contributor. The hole averages three translucent/opaque edges.
            assert_eq!(plain[(2, 1)].0, [0; 4]);
            assert_eq!(bleed[(2, 1)].0, [210, 20, 50, 0]);
            assert_eq!(plain[(3, 4)].0, [99, 55, 77, 0]);
            assert_eq!(bleed[(3, 4)].0, [47, 59, 88, 0]);
            let metadata = |sprites: &[Sprite], alpha| {
                sequence_tpsheet::encode(&exported, bleed.dimensions(), files, sprites, alpha)
                    .unwrap()
            };
            let off = metadata(&bounds, AlphaHandling::Keep);
            let on = metadata(&sprites, options.alpha_handling());
            let clear = Options {
                clear_transparent_rgb: true,
                ..options.for_preview()
            };
            let (cleared, clear_bounds) = render(files, clear, &BTreeMap::new()).unwrap();
            super::super::save(&cleared, &exported).unwrap();
            let reopened = decode(&exported).unwrap();
            assert_eq!(plain.dimensions(), reopened.dimensions());
            for (before, after) in plain.pixels().zip(reopened.pixels()) {
                assert_eq!(after.0, if before[3] == 0 { [0; 4] } else { before.0 });
            }
            assert_eq!(clear.for_preview(), options.for_preview());
            assert_eq!(
                off.replace("KeepTransparentPixels", "ClearTransparentPixels"),
                metadata(&clear_bounds, clear.alpha_handling())
            );
            let pma = Options {
                alpha_bleed: false,
                premultiply_alpha: true,
                ..options
            };
            let (premultiplied, pma_bounds) = render(files, pma, &BTreeMap::new()).unwrap();
            super::super::save(&premultiplied, &exported).unwrap();
            let reopened = decode(&exported).unwrap();
            assert_eq!(reopened[(3, 2)].0, [14, 1, 3, 17]);
            assert_eq!(reopened[(2, 3)].0, [31, 96, 50, 255]);
            assert_eq!(reopened[(3, 4)].0, [0; 4]);
            assert_eq!(pma.for_preview(), options.for_preview());
            assert_eq!(
                off.replace("KeepTransparentPixels", "PremultiplyAlpha"),
                metadata(&pma_bounds, pma.alpha_handling())
            );
            assert!(on.contains(":alphahandling=ReduceBorderArtifacts"));
            assert_eq!(
                off.replace("KeepTransparentPixels", "ReduceBorderArtifacts"),
                on
            );
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(exported).unwrap();
    }
}
