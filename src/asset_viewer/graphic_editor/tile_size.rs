use super::*;
use image::{GrayImage, Luma, imageops};

impl Editor {
    pub(super) fn tile_canvas_size_inputs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("画布尺寸"));
            ui.add(egui::DragValue::new(&mut self.width).range(2..=MAX_SIDE));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut self.height).range(2..=MAX_SIDE));
            let align = |v: u32, step| v.div_ceil(step) * step;
            let size = [
                align(self.width, if self.hex == 2 { 4 } else { 2 }),
                align(self.height, if self.hex == 1 { 4 } else { 2 }),
            ];
            if ui
                .add_enabled(
                    (size[0], size[1]) != self.pixels.dimensions(),
                    egui::Button::new(tr("修改尺寸")),
                )
                .clicked()
            {
                self.pending_tile_size = Some(size);
            }
            if ui.button(tr("新建空白")).clicked() {
                self.reset_document(RgbaImage::new(size[0], size[1]));
            }
        });
    }

    pub(super) fn tile_size_confirmation(&mut self, ui: &egui::Ui) {
        let Some(size @ [w, h]) = self.pending_tile_size else {
            return;
        };
        let (old_w, old_h) = self.pixels.dimensions();
        let valid = self.check_tile_canvas_size(size);
        let (decision, dismissed) = editor_confirmation_response(
            ui,
            egui::Modal::new(ui.id().with("tile_resize")),
            tr("修改画布尺寸"),
            &format!("{old_w} × {old_h} px  →  {w} × {h} px"),
            tr("取消"),
            tr("确定"),
            valid.is_ok(),
            |ui| {
                ui.label(tr(
                    "全部格子、图层、蒙版和工程素材将按中心调整。平铺接缝可能改变。",
                ));
                if w < old_w || h < old_h {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        tr("缩小会裁去新边界外的像素和蒙版内容。"),
                    );
                }
                if w > old_w || h > old_h {
                    ui.label(tr("扩展区域透明，已有像素保持原大小。"));
                }
                if self.selection.mask.is_some() {
                    ui.label(tr("当前像素选区将被清除。"));
                }
                ui.label(tr("此修改可撤销，保存工程后写入文件。"));
                if let Err(reason) = valid {
                    ui.colored_label(ui.visuals().error_fg_color, tr(reason));
                }
            },
        );
        if dismissed || decision.is_some() {
            self.pending_tile_size = None;
        }
        if !dismissed && decision == Some(true) {
            if let Err(reason) = self.resize_tile_canvas(size) {
                self.message = reason;
            }
        }
    }

    fn check_tile_canvas_size(&self, [w, h]: [u32; 2]) -> Result<(), &'static str> {
        if !(2..=MAX_SIDE).contains(&w)
            || !(2..=MAX_SIDE).contains(&h)
            || w % (if self.hex == 2 { 4 } else { 2 }) != 0
            || h % (if self.hex == 1 { 4 } else { 2 }) != 0
        {
            return Err("无效的 Tile 工程或超出尺寸限制。");
        }
        let area = w as usize * h as usize;
        let tile_bytes = area * 4 * self.tiles.len();
        if tile_bytes > 16 * 1024 * 1024 {
            return Err("格子独立副本超出64张或16 MiB限制，请减少行列或缩小画布。");
        }
        if area * 4 * self.materials.len() > 16 * 1024 * 1024 {
            return Err("素材库最多64项、总像素16 MiB。");
        }
        let masks = self
            .layers
            .iter()
            .filter(|l| {
                l.settings.mask.is_some()
                    || l.settings.vector.as_ref().is_some_and(|v| v.fill.is_none())
            })
            .count();
        if tile_bytes * self.layers.len() + area * self.tiles.len() * masks > LAYER_BYTES {
            return Err("调整后的图层与蒙版超过内存上限。");
        }
        Ok(())
    }

    fn resize_tile_canvas(&mut self, size @ [w, h]: [u32; 2]) -> Result<(), String> {
        let (old_w, old_h) = self.pixels.dimensions();
        if (w, h) == (old_w, old_h) {
            return Ok(());
        }
        self.check_tile_canvas_size(size).map_err(tr)?;
        let dx = (i64::from(w) - i64::from(old_w)) / 2;
        let dy = (i64::from(h) - i64::from(old_h)) / 2;
        let shift = egui::vec2(dx as f32, dy as f32);
        let center_pixels = |source: &RgbaImage| {
            let mut canvas = RgbaImage::new(w, h);
            imageops::replace(&mut canvas, source, dx, dy);
            canvas
        };
        // Origins are cell corners on the Tile lattice. The editable geometry keeps
        // its size and moves with its cell, including shapes that cross a seam.
        let cell_origin = |[x, y]: [i32; 2]| {
            [
                (f64::from(x) * f64::from(w) / f64::from(old_w)).round() as i32,
                (f64::from(y) * f64::from(h) / f64::from(old_h)).round() as i32,
            ]
        };
        let geometry = Editor {
            pixels: RgbaImage::new(w, h),
            tiles: vec![RgbaImage::default(); self.tiles.len()],
            diamond: self.diamond,
            hex: self.hex,
            wrap: self.wrap,
            multiple: self.multiple,
            columns: self.columns,
            rows: self.rows,
            layout: self.layout.clone(),
            selected: self.selected,
            selected_slot: self.selected_slot,
            ..Default::default()
        };
        if self.layers.iter().any(|l| l.settings.text.is_some())
            && self.font_samples.catalog.is_none()
        {
            self.font_samples.catalog = Some(std::sync::Arc::new(
                text_layer::font_samples::Catalog::read(),
            ));
        }
        // Stage fallible text/vector rasterization before the edit enters undo history.
        let mut rendered = Vec::with_capacity(self.layers.len());
        for layer in &self.layers {
            let mut vector = layer.settings.vector.clone();
            let mut origin = layer.settings.vector_origin;
            let mut text = layer.settings.text.clone();
            let images = if let Some(shape) = &mut vector {
                origin = self.vector_origin(origin).map(cell_origin);
                *shape = shape.transformed(|p| p + shift, Vec2::splat(1.), 0.);
                if !shape.valid() {
                    return Err(tr("当前图像超出编辑画布限制。").into());
                }
                Some(
                    geometry
                        .render_vector_tiles(shape, origin)
                        .ok_or_else(|| tr("当前图像超出编辑画布限制。").to_owned())?,
                )
            } else if let Some(style) = &mut text {
                style.tile_origin = style.tile_origin.map(cell_origin);
                let fonts = self.font_samples.catalog.as_ref().unwrap();
                // Projects store the rendered text. Keep those pixels if the font
                // is unavailable on this machine, and retain the editable settings.
                if fonts.contains(&style.family) {
                    Some(geometry.render_text_tiles(style, fonts)?)
                } else {
                    None
                }
            } else {
                None
            };
            rendered.push((vector, origin, text, images));
        }
        self.record_layer_change();
        for (layer, (vector, origin, text, images)) in self.layers.iter_mut().zip(rendered) {
            let vector_mask = vector.as_ref().is_some_and(|shape| shape.fill.is_none());
            if let Some(masks) = &mut layer.settings.mask {
                if !vector_mask {
                    for mask in masks {
                        let old = GrayImage::from_raw(old_w, old_h, std::mem::take(mask))
                            .expect("valid Tile mask");
                        let mut new = GrayImage::from_pixel(w, h, Luma([255]));
                        imageops::replace(&mut new, &old, dx, dy);
                        *mask = new.into_raw();
                    }
                }
            }
            match images {
                Some(images) if !vector_mask => layer.tiles = images,
                images => {
                    for tile in &mut layer.tiles {
                        *tile = center_pixels(tile);
                    }
                    if let Some(images) = images {
                        layer.settings.mask = Some(
                            images
                                .iter()
                                .map(|im| im.pixels().map(|p| p[3]).collect())
                                .collect(),
                        );
                    }
                }
            }
            layer.settings.vector = vector;
            layer.settings.vector_origin = origin;
            layer.settings.text = text;
        }
        for material in &mut self.materials {
            material.pixels = center_pixels(&material.pixels);
        }
        self.material_thumbnails.clear();
        self.tiles = self.layers[self.active_layer].tiles.clone();
        self.pixels = self.tiles[self.selected].clone();
        (self.width, self.height) = (w, h);
        self.footprint = size;
        self.selection.clear();
        self.layer_drag = None;
        self.layer_detail = None;
        self.text_dialog = None;
        self.invalidate_textures();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_resize_preserves_slot_mapping_and_is_one_undoable_edit() {
        let mut editor = Editor::default();
        editor.diamond = false;
        editor.set_single_tile(RgbaImage::new(8, 4));
        editor.set_preview_layout(true, 2, 1);
        editor.select_slot(1);
        let active = editor.active_layer;
        let selected = editor.selected;
        let marker = Rgba([120, 200, 44, 87]);
        editor.pixels.put_pixel(3, 2, marker);
        editor.layers[active].settings.mask = Some(vec![vec![17; 32]; 2]);
        editor.add_material("grass".into(), RgbaImage::from_pixel(8, 4, marker));
        let before = editor.snapshot();
        let undo = editor.undo.len();

        editor.resize_tile_canvas([4, 8]).unwrap();
        assert_eq!(editor.pixels.dimensions(), (4, 8));
        assert_eq!(editor.pixels.get_pixel(1, 4), &marker);
        assert_eq!(editor.pixels.get_pixel(1, 0).0, [0; 4]);
        assert_eq!((editor.active_layer, editor.selected), (active, selected));
        assert_eq!(editor.layout, before.layout);
        assert!(
            editor
                .layers
                .iter()
                .flat_map(|l| &l.tiles)
                .all(|t| t.dimensions() == (4, 8))
        );
        let mask = &editor.layers[active].settings.mask.as_ref().unwrap()[selected];
        assert_eq!((mask[0], mask[4 * 4 + 1]), (255, 17));
        assert_eq!(editor.materials[0].pixels.get_pixel(1, 4), &marker);
        assert_eq!(editor.undo.len(), undo + 1);
        let resized = editor.snapshot();
        editor.history(false);
        assert!(editor.snapshot() == before);
        editor.history(true);
        assert!(editor.snapshot() == resized);
    }

    #[test]
    fn invalid_or_unchanged_sizes_leave_the_document_and_history_intact() {
        let mut editor = Editor::default();
        editor.set_single_tile(RgbaImage::new(8, 4));
        editor.hex = 1;
        editor.diamond = false;
        let before = editor.snapshot();
        let undo = editor.undo.len();
        assert!(editor.resize_tile_canvas([8, 6]).is_err());
        editor.resize_tile_canvas([8, 4]).unwrap();
        assert!(editor.snapshot() == before);
        assert_eq!(editor.undo.len(), undo);
    }
}
