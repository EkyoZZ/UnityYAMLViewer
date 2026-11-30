//! Compatibility path for a canvas that the native shader cannot draw.
//! Only rasterize visible screen pixels, and reuse them until the view changes.
use super::{egui, scene};

#[derive(PartialEq)]
struct View {
    size: [usize; 2],
    offset: egui::Vec2,
    scale: egui::Vec2,
    region: egui::Rect,
}

#[derive(Default)]
pub(super) struct Cache {
    last: Option<(View, egui::TextureHandle)>,
}

impl Cache {
    pub(super) fn paint(
        &mut self,
        painter: &egui::Painter,
        visible: egui::Rect,
        placement: &super::Placement,
        tint: egui::Color32,
        source: &scene::Texture,
    ) {
        let dpi = painter.pixels_per_point();
        let visible = visible.intersect(painter.ctx().screen_rect());
        let start = (visible.min.to_vec2() * dpi).round();
        let size = (visible.max.to_vec2() * dpi).round() - start;
        if size.x < 1. || size.y < 1. {
            return;
        }
        let view = View {
            size: [size.x as usize, size.y as usize],
            offset: start - placement.origin,
            scale: placement.scale,
            region: placement.region,
        };
        if self.last.as_ref().is_none_or(|(last, _)| *last != view) {
            let pixels = resample(&view, source);
            let texture = painter.ctx().load_texture(
                "canvas-compatibility",
                pixels,
                egui::TextureOptions::NEAREST,
            );
            self.last = Some((view, texture));
        }
        let screen = egui::Rect::from_min_size((start / dpi).to_pos2(), size / dpi);
        painter.image(
            self.last.as_ref().unwrap().1.id(),
            screen,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            tint,
        );
    }
}

fn axis(
    count: usize,
    offset: f32,
    scale: f32,
    lo: f32,
    hi: f32,
    length: u32,
    repeat: bool,
) -> Vec<Vec<(usize, f32)>> {
    // A one-texel box is bilinear. A one-screen-pixel box gives area reduction
    // below 1x and the sharp bilinear edge profile at 2x and above.
    let width = if scale > 1. && scale < 2. {
        1.
    } else {
        scale.recip()
    };
    let last = length as i32 - 1;
    let first_sample = (lo.round() as i32).clamp(0, last);
    let last_sample = (hi.round() as i32 - 1).clamp(first_sample, last);
    (0..count)
        .map(|out| {
            let center = lo + (offset + out as f32 + 0.5) / scale;
            let left = center - width * 0.5;
            let right = center + width * 0.5;
            (left.floor() as i32..right.ceil() as i32)
                .map(|i| {
                    let weight = (right.min(i as f32 + 1.) - left.max(i as f32)) / width;
                    let index = if repeat {
                        i.rem_euclid(length as i32)
                    } else {
                        i.clamp(first_sample, last_sample)
                    };
                    (index as usize, weight)
                })
                .collect()
        })
        .collect()
}

fn resample(view: &View, source: &scene::Texture) -> egui::ColorImage {
    let xs = axis(
        view.size[0],
        view.offset.x,
        view.scale.x,
        view.region.left(),
        view.region.right(),
        source.size[0],
        source.repeat[0],
    );
    let ys = axis(
        view.size[1],
        view.offset.y,
        view.scale.y,
        view.region.top(),
        view.region.bottom(),
        source.size[1],
        source.repeat[1],
    );
    let mut pixels = Vec::with_capacity(view.size[0] * view.size[1]);
    for row in &ys {
        for col in &xs {
            let mut color = [0.; 4];
            for &(y, wy) in row {
                for &(x, wx) in col {
                    let i = (y * source.size[0] as usize + x) * 4;
                    for (value, &byte) in color.iter_mut().zip(&source.rgba[i..i + 4]) {
                        *value += byte as f32 * wx * wy;
                    }
                }
            }
            let [r, g, b, a] = color.map(|v| v.round() as u8);
            pixels.push(egui::Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    egui::ColorImage {
        size: view.size,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_white_edge_keeps_one_pixel_transition_at_high_zoom() {
        for (scale, expected) in [
            (0.5, vec![128]),
            (1., vec![0, 255]),
            (1.5, vec![0, 128, 255]),
            (2., vec![0, 0, 255, 255]),
            (2.54, vec![0, 0, 117, 255, 255]),
            (4.45, vec![0, 0, 0, 0, 140, 255, 255, 255, 255]),
        ] {
            let taps = axis(expected.len(), 0., scale, 0., 2., 2, false);
            for (weights, want) in taps.iter().zip(expected) {
                let actual: f32 = weights.iter().map(|&(i, w)| i as f32 * w * 255.).sum();
                assert!(
                    (actual - want as f32).abs() <= 1.,
                    "scale {scale}: {actual} vs {want}"
                );
            }
        }
    }
}
