use super::*;

pub(super) struct Document {
    pub path: PathBuf,
    pub(super) surface: crate::model_preview::painting::Surface,
    pub(super) slots: std::collections::BTreeMap<usize, Editor>,
    pub(super) pending_slot: Option<usize>,
    pub(super) switch_ready: bool,
    pub(super) slot_paths: std::collections::BTreeMap<usize,PathBuf>,
    pub(super) binding_stamp: Option<(usize,u64)>,
    split: bool,
    split_width: f32,
    flat_rect: Option<egui::Rect>,
    pub(super) shared_toolbar: Option<egui::Rect>,
    zoom_drag: Option<(Pos2, f32, Vec2)>,
}

impl Editor {
    pub(super) fn current_zoom(&self) -> f32 {
        if self.model_mode {
            if let Some(model) = &self.model {
                return model.surface.view().0;
            }
        }
        self.zoom
    }

    pub(super) fn set_current_zoom(&mut self, next: f32) {
        if self.model_mode {
            if let Some(model) = &mut self.model {
                let (before, pan) = model.surface.view();
                model.surface.set_view(next, pan * (next / before));
                return;
            }
        }
        self.pan *= next / self.zoom;
        self.zoom = next;
    }
    pub(super) fn attach_model(&mut self, path: &Path) {
        match crate::model_preview::painting::Surface::load(path) {
            Ok(surface) => {
                self.model = Some(Document {
                    path: path.to_owned(),
                    surface,
                    slots: Default::default(),
                    pending_slot: None,
                    switch_ready: false,
                    slot_paths: Default::default(),binding_stamp:None,
                    split: false, split_width: 300., flat_rect: None, shared_toolbar: None,
                    zoom_drag: None,
                });
                self.model_mode = true;
            }
            Err(error) => self.message = error,
        }
    }

    pub(super) fn model_bindings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Model");
            if ui.button(tr("加载模型")).clicked() {
                self.finish_stroke();
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("FBX / OBJ", &["fbx", "obj"])
                    .pick_file()
                {
                    self.attach_model(&path);
                }
            }
        });
        if let Some(model) = &self.model {
            ui.add(
                egui::Label::new(model.path.file_name().unwrap_or_default().to_string_lossy())
                    .truncate(),
            )
            .on_hover_text(model.path.display().to_string());
        }
        ui.horizontal(|ui| {
            ui.label(tr("贴图"));
            if ui.button(tr("加载贴图")).clicked() {
                self.finish_stroke();
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Texture", &["psd", "png", "tga", "jpg", "jpeg", "bmp"])
                    .pick_file()
                {
                    if self.changed { self.model_texture_pending = Some(path); }
                    else { self.model_texture_request = Some(path); }
                }
            }
        });
        if let Some(path) = &self.image_target {
            ui.add(
                egui::Label::new(path.file_name().unwrap_or_default().to_string_lossy()).truncate(),
            )
            .on_hover_text(path.display().to_string());
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            ui.spacing_mut().interact_size.y = 22.;
            if let Some(model) = &mut self.model {
                if let Some(slot) = model.surface.controls(ui) {
                    model.pending_slot = Some(slot);
                }
            }
            if ui.add_enabled(self.model.is_some(),egui::Button::new(tr("添加UV层"))).clicked() {self.add_uv_layer();}
            if let Some(model) = &mut self.model {
                let response = ui.add_sized([24., 22.], egui::Button::new("").selected(model.split));
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), model.split, tr("分屏显示")));
                let visuals = ui.style().interact_selectable(&response, model.split);
                let rect = egui::Rect::from_center_size(response.rect.center(), egui::vec2(16., 14.));
                let stroke = egui::Stroke::new(1_f32, visuals.text_color());
                ui.painter().rect_stroke(rect, 0., stroke, egui::StrokeKind::Inside);
                ui.painter().vline(rect.center().x, rect.y_range(), stroke);
                if response.on_hover_text(tr("分屏显示")).clicked() {
                    model.split = !model.split;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            if let Some(model) = &mut self.model { model.surface.wire_controls(ui); }
        });
        if self.model_texture_pending.is_some() { self.texture_confirmation(ui); }
        else { self.slot_confirmation(ui); }
        ui.small(tr(
            "左键绘画 · Ctrl+左键/右键旋转 · Alt+左键取色 · 空格+左键/中键平移 · 滚轮缩放",
        ));
    }

    fn texture_confirmation(&mut self, ui: &mut egui::Ui) {
        let Some(path) = self.model_texture_pending.clone() else { return; };
        self.finish_stroke();
        let mut answer = None;
        let modal = egui::Modal::new(ui.id().with("model_texture_load")).show(ui.ctx(), |ui| {
            ui.label(tr("当前贴图有未保存的修改，如何加载另一张贴图？"));
            ui.label(path.display().to_string());
            if !self.message.is_empty() { ui.label(&self.message); }
            ui.horizontal(|ui| {
                if ui.button(tr("取消")).clicked() { answer = Some(0); }
                if ui.button(tr("放弃修改并加载")).clicked() { answer = Some(1); }
                if ui.button(tr("保存后加载")).clicked() { answer = Some(2); }
            });
        });
        if modal.should_close() && answer.is_none() { answer = Some(0); }
        match answer {
            Some(0) => self.model_texture_pending = None,
            Some(1) => {
                self.model_texture_pending = None;
                self.model_texture_request = Some(path);
                self.model_texture_discard = true;
            }
            Some(2) => {
                let source = self.image_target.clone()
                    .or_else(|| self.model.as_ref().map(|m|m.path.with_extension("psd")))
                    .unwrap_or_else(||path.with_extension("psd"));
                self.save_image(&source, self.image_target.is_none() || self.image_readonly);
                if !self.changed {
                    self.model_texture_pending = None;
                    self.model_texture_request = Some(path);
                }
            }
            _ => {}
        }
    }

    fn slot_confirmation(&mut self, ui: &mut egui::Ui) {
        let Some(slot) = self.model.as_ref().and_then(|model| model.pending_slot) else {
            return;
        };
        self.finish_stroke();
        if self.model.as_ref().is_some_and(|model|model.slot_paths.get(&slot).zip(model.slot_paths.get(&model.surface.slot)).is_some_and(|(a,b)|same_file(a,b))) {
            self.model.as_mut().unwrap().switch_ready=true;
            return;
        }
        if !self.changed {
            self.model.as_mut().unwrap().switch_ready = true;
            return;
        }
        let mut answer = None;
        let modal = egui::Modal::new(ui.id().with("material_slot_switch")).show(ui.ctx(), |ui| {
            ui.label(tr("当前贴图有未保存的修改，是否保存后切换材质槽？"));
            ui.label(format!(
                "mat{} → mat{slot}",
                self.model.as_ref().unwrap().surface.slot
            ));
            if !self.message.is_empty() {
                ui.label(&self.message);
            }
            ui.horizontal(|ui| {
                if ui.button(tr("取消")).clicked() {
                    answer = Some(0);
                }
                if ui.button(tr("暂不保存")).clicked() {
                    answer = Some(1);
                }
                if ui.button(tr("保存并切换")).clicked() {
                    answer = Some(2);
                }
            });
        });
        if modal.should_close() && answer.is_none() {
            answer = Some(0);
        }
        match answer {
            Some(0) => self.model.as_mut().unwrap().pending_slot = None,
            Some(1) => self.model.as_mut().unwrap().switch_ready = true,
            Some(2) => {
                let source = self
                    .image_target
                    .clone()
                    .unwrap_or_else(|| self.model.as_ref().unwrap().path.with_extension("psd"));
                self.save_image(&source, self.image_target.is_none() || self.image_readonly);
                if !self.changed {
                    self.model.as_mut().unwrap().switch_ready = true;
                }
            }
            _ => {}
        }
    }

    fn add_uv_layer(&mut self) {
        self.finish_stroke();
        let Some(model)=&self.model else {return;};
        let image=model.surface.uv_image(self.pixels.width(),self.pixels.height());
        if !self.insert_empty_layer(true) {return;}
        self.pixels=image;self.layers[self.active_layer].name="UV".into();
        self.layers[self.active_layer].settings.blend=layer_properties::Blend::Multiply;
        self.layers[self.active_layer].locked=true;
        self.sync_layer();self.changed=true;self.revision=self.revision.wrapping_add(1);self.invalidate_textures();
    }
    pub(super) fn model_split_controls(&mut self, ui: &mut egui::Ui, fit_shortcut: bool) -> bool {
        if !self.model_mode || !self.model.as_ref().is_some_and(|m|m.split) { return false; }
        let rect = self.model.as_ref().unwrap().flat_rect;
        let fit_image = fit_shortcut && rect.is_some_and(|r| ui.input(|i|i.pointer.hover_pos()).is_some_and(|p|r.contains(p)));
        ui.push_id("split_image_zoom", |ui| {
            ui.horizontal(|ui| {
                ui.label("Image");
                if ui.button(tr("适应画布")).clicked() || fit_image {
                    if let Some(rect) = rect {
                        let area = self.guides.area(rect);
                        let size = self.edit_size();
                        self.pan = Vec2::ZERO;
                        self.zoom = (((area.width()-20.).max(1.)/size.x).min((area.height()-20.).max(1.)/size.y)*ui.ctx().pixels_per_point()).clamp(self.minimum_zoom(),64.);
                    }
                }
                let mut percent = self.zoom*100.;
                if ui.add(egui::DragValue::new(&mut percent).range(self.minimum_zoom()*100. ..=6400.).speed(25.).max_decimals(2).suffix("%")).changed() {
                    let next = percent/100.;
                    self.pan *= next/self.zoom;
                    self.zoom = next;
                }
            });
        });
        ui.separator();
        ui.push_id("split_model_zoom", |ui| {
            ui.horizontal(|ui| {
                ui.label("Model");
                if ui.button(tr("适应画布")).clicked() || (fit_shortcut && !fit_image) {
                    self.model.as_mut().unwrap().surface.set_view(1.,Vec2::ZERO);
                }
                let mut percent = self.current_zoom()*100.;
                if ui.add(egui::DragValue::new(&mut percent).range(1. ..=6400.).speed(25.).max_decimals(2).suffix("%")).changed() {
                    self.set_current_zoom(percent/100.);
                }
            });
        });
        true
    }
    pub(super) fn model_workspace(&mut self,ui:&mut egui::Ui) {
        if !self.model.as_ref().is_some_and(|m|m.split) {self.model_canvas(ui);return;}
        let rect=ui.available_rect_before_wrap();
        if rect.width()<286. {self.model.as_mut().unwrap().flat_rect=None;self.model_canvas(ui);return;}
        let width=self.model.as_ref().unwrap().split_width.clamp(200.,rect.width()-86.);
        let divider=egui::Rect::from_min_size(egui::pos2(rect.left()+width,rect.top()),egui::vec2(6.,rect.height()));
        let response=ui.interact(divider,ui.id().with("model_split"),egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if response.dragged() {self.finish_stroke();self.model.as_mut().unwrap().split_width=(width+ui.input(|i|i.pointer.delta().x)).clamp(200.,rect.width()-86.);}
        ui.painter().vline(divider.center().x, divider.y_range(), egui::Stroke::new(1_f32,ui.visuals().widgets.noninteractive.bg_stroke.color));
        let left=egui::Rect::from_min_max(rect.min,egui::pos2(divider.left(),rect.bottom()));
        self.model.as_mut().unwrap().flat_rect = Some(left);
        let right=egui::Rect::from_min_max(egui::pos2(divider.right(),rect.top()),rect.max);
        let toolbar = self.floating_tools(ui,rect);
        self.model.as_mut().unwrap().shared_toolbar = Some(toolbar);
        let mut flat=ui.new_child(egui::UiBuilder::new().id_salt("model_flat").max_rect(left));
        flat.set_clip_rect(left.intersect(ui.clip_rect()));self.merged_canvas(&mut flat);
        let mut model=ui.new_child(egui::UiBuilder::new().id_salt("model_3d").max_rect(right));
        model.set_clip_rect(right.intersect(ui.clip_rect()));self.model_canvas(&mut model);
        self.model.as_mut().unwrap().shared_toolbar = None;
        ui.allocate_rect(rect,egui::Sense::hover());
    }
    pub(super) fn model_canvas(&mut self, ui: &mut egui::Ui) {
        if self.model.is_none() {
            return;
        }
        let composite = self.composite(0);
        if let Some(model)=&mut self.model {
            if model.binding_stamp!=Some((model.surface.slot,self.revision)) {
                let path=model.slot_paths.get(&model.surface.slot);
                let slots:Vec<_>=model.slot_paths.iter().filter(|(_,other)|path.is_some_and(|path|same_file(path,other))).map(|(&slot,_)|slot).collect();
                model.surface.share_texture(&slots,&composite);
                model.binding_stamp=Some((model.surface.slot,self.revision));
            }
        }
        let pan = ui.input(|i| Shortcut::Pan.down(i)) && !Self::text_input_active(ui.ctx());
        let rotate = !pan && ui.input(|i| i.modifiers.ctrl && !i.modifiers.alt);
        if pan || rotate {
            self.finish_stroke();
        }
        let area=ui.available_rect_before_wrap();
        if !self.background_custom && !(self.plain_image && !self.image_alpha) {
            ui.painter().add(crate::static_preview::background_shape(area,"checker",self.background_color));
        } else {
            self.paint_background(ui.painter(),area,area.min,Vec2::splat(1.0));
        }
        let (response, hits) =
            self.model
                .as_mut()
                .unwrap()
                .surface
                .show(ui, &composite, self.revision, pan);
        let toolbar = self.floating_tools(ui, response.rect);
        let over_tools = self.toolbar.dragging
            || ui
                .input(|i| i.pointer.hover_pos())
                .is_some_and(|p| toolbar.contains(p));
        let tools = self.tool;
        if over_tools || pan || rotate {
            self.finish_stroke();
            self.model.as_mut().unwrap().zoom_drag = None;
            return;
        }
        if tools == Tool::Zoom {
            self.finish_stroke();
            let model = self.model.as_mut().unwrap();
            let out = ui.input(|i| i.modifiers.alt);
            if let Some(pointer) = response
                .hover_pos()
                .or_else(|| response.interact_pointer_pos())
            {
                paint_zoom_cursor(ui, pointer, out);
                if response.clicked_by(egui::PointerButton::Primary) {
                    let (_, initial, pan) = model.zoom_drag.unwrap_or_else(|| {
                        let (zoom, pan) = model.surface.view();
                        (pointer, zoom, pan)
                    });
                    let next = click_zoom(initial, out, 64.);
                    let offset = pointer - response.rect.center();
                    model
                        .surface
                        .set_view(next, offset - (offset - pan) * (next / initial));
                    ui.ctx().request_repaint();
                }
                if response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()) {
                    let (zoom, pan) = model.surface.view();
                    let (anchor, initial, pan) =
                        *model.zoom_drag.get_or_insert((pointer, zoom, pan));
                    let (zoom, pan) = drag_zoom(
                        anchor,
                        initial,
                        pan,
                        pointer.x - anchor.x,
                        response.rect.center(),
                        0.01,
                    );
                    model.surface.set_view(zoom, pan);
                    ui.ctx().request_repaint();
                }
            }
            if !ui.input(|i| i.pointer.primary_down()) {
                model.zoom_drag = None;
            }
            return;
        }
        self.model.as_mut().unwrap().zoom_drag = None;
        if response.hovered()
            && matches!(tools, Tool::Brush | Tool::Eraser)
            && !ui
                .input(|i| i.modifiers.alt || i.pointer.secondary_down() || i.pointer.middle_down())
        {
            if let Some(pointer) = response.hover_pos() {
                let diameter = if self.soft_brush {
                    self.pressure_size(self.pen.current) as f32
                } else {
                    self.brush_size as f32
                };
                let outline = self.model.as_ref().unwrap().surface.brush_outline(
                    response.rect,
                    pointer,
                    diameter,
                    self.pixels.dimensions(),
                    !self.soft_brush && diameter <= 3.,
                );
                if !outline.is_empty() {
                    let painter = ui.painter_at(response.rect.intersect(ui.clip_rect()));
                    painter.add(egui::Shape::closed_line(
                        outline.clone(),
                        egui::Stroke::new(3_f32, Color32::BLACK),
                    ));
                    painter.add(egui::Shape::closed_line(
                        outline,
                        egui::Stroke::new(1_f32, Color32::WHITE),
                    ));
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::None);
                }
            }
        }
        if !matches!(tools, Tool::Brush | Tool::Eraser | Tool::Eyedropper) {
            ui.label(tr("此工具请切到 Image 使用"));
            self.finish_stroke();
            return;
        }
        for hit in hits {
            let Some(uv) = hit else {
                self.last = None;
                self.brush_sampler = Default::default();
                continue;
            };
            let (w, h) = self.pixels.dimensions();
            let x = (uv[0].rem_euclid(1.) * w as f32)
                .floor()
                .min((w - 1) as f32) as i32;
            let y = ((1. - uv[1].rem_euclid(1.)) * h as f32)
                .floor()
                .min((h - 1) as f32) as i32;
            if tools == Tool::Eyedropper || ui.input(|i| i.modifiers.alt) {
                self.pick_visible_pixel(0, x as u32, y as u32);
            } else {
                // Screen samples are independently projected. Connecting distant
                // UV islands would draw a false line across unrelated texels.
                let point = (x - w as i32 / 2, y - h as i32 / 2);
                self.brush_sampler.reset();
                self.plane_stroke(point, point, false);
                self.last = Some(point);
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) || response.drag_stopped() {
            self.finish_stroke();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn model_brush_edits_share_image_layers_history_and_psd_export() {
        let mut editor = Editor::default();
        editor.init_image(&RgbaImage::from_pixel(16, 16, Rgba([10, 20, 30, 255])));
        assert!(editor.insert_empty_layer(false));
        editor.tool = Tool::Brush;
        editor.soft_brush = false;
        editor.brush_size = 1;
        editor.color = [200, 40, 60, 255];
        let before = editor.composite(0);
        editor.plane_stroke((0, 0), (0, 0), false);
        editor.finish_stroke();
        let painted = editor.composite(0);
        assert_ne!(painted, before);
        editor.history(false);
        assert_eq!(editor.composite(0), before);
        editor.history(true);
        assert_eq!(editor.composite(0), painted);
        assert_eq!(editor.layers.len(), 2);
        editor.sync_layer();
        let mut psd = Cursor::new(Vec::new());
        editor.encode_image(&mut psd, "psd").unwrap();
        assert_eq!(&psd.get_ref()[..4], b"8BPS");
        // Locate the layer-info section after color-mode and resource blocks.
        let bytes = psd.get_ref();
        let mut at = 26;
        for _ in 0..2 {
            let length = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
            at += 4 + length;
        }
        assert_eq!(
            i16::from_be_bytes(bytes[at + 8..at + 10].try_into().unwrap()).abs(),
            2
        );
        for ext in ["png", "tga"] {
            let mut output = Cursor::new(Vec::new());
            editor.encode_image(&mut output, ext).unwrap();
            let decoded = image::load_from_memory_with_format(
                output.get_ref(),
                if ext == "png" {
                    image::ImageFormat::Png
                } else {
                    image::ImageFormat::Tga
                },
            )
            .unwrap()
            .into_rgba8();
            assert_eq!(decoded, painted);
        }
    }
}
