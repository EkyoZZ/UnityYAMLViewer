//! Editable FBX/OBJ texture projection shares normalized preview geometry.
use super::*;

pub(crate) struct Surface {
    model: Model,
    camera: Camera,
    texture: Option<egui::TextureHandle>,
    stamp: Option<(u64, [usize; 2], [u32; 5], usize)>,
    pub slot: usize,
    shared_slots: Vec<usize>,
    wire: bool,
    image_wire: bool,
    color: [u8; 3],
    model_border: bool,
    image_border: bool,
    border_color: [u8; 3],
    boundary_edges: Vec<[bool; 3]>,
}

fn mirror_for_painting(triangles:&mut [Triangle]) {
    for triangle in triangles {
        for point in &mut triangle.points {point[0]=-point[0];}
        // Reflection reverses handedness: restore the imported front-face winding
        // while keeping every vertex paired with its original UV.
        triangle.points.swap(1,2);
        triangle.uv.swap(1,2);
    }
}

impl Surface {
    pub(crate) fn view(&self) -> (f32, egui::Vec2) {
        (self.camera.zoom, self.camera.pan)
    }

    pub(crate) fn set_view(&mut self, zoom: f32, pan: egui::Vec2) {
        self.camera.zoom = zoom.clamp(0.01, 64.);
        self.camera.pan = pan;
    }
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let mut resources = Resources::default();
        let (scene, scale) = resources.fbx(path, true)?;
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("obj"))
            && scene
                .meshes
                .iter()
                .any(|mesh| mesh.num_faces > 0 && !mesh.vertex_uv.exists)
        {
            return Err(crate::localization::tr(
                "OBJ 缺少 UV，无法绘画或预览 UV；请先在建模软件中展开 UV 后重新导出。",
            )
            .into());
        }
        let catalog = HashMap::new();
        let materials = imported_material_paths(path, &catalog);
        // Use FBX material IDs across mesh nodes, matching standalone preview.
        let mut model = model_from_scene(
            &scene,
            scale,
            &materials,
            &catalog,
            None,
            true,
            false,
            &mut resources,
            Some(&HashMap::new()),
        )?;
        if model.triangles.is_empty() {
            return Err("没有可绘制的网格".into());
        }
        normalize(&mut model.triangles);
        mirror_for_painting(&mut model.triangles);
        if model.materials.is_empty() {
            model.materials.push(Material::default());
        }
        let boundary_edges = uv_boundary_edges(&model.triangles);
        Ok(Self {
            boundary_edges,
            model_border: false,
            image_border: false,
            border_color: [30, 255, 80],
            model,
            camera: Camera::default(),
            texture: None,
            stamp: None,
            slot: 0, shared_slots:Vec::new(),
            wire: false,
            image_wire: false,
            color: [30, 170, 255],
        })
    }

    pub(crate) fn controls(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        let mut selected = self.slot;
        ui.spacing_mut().combo_width = 48.;
        egui::ComboBox::from_id_salt("model_paint_slot")
            .width(48.)
            .selected_text(format!("mat{}", self.slot))
            .show_ui(ui, |ui| {
                for slot in 0..self.model.materials.len() {
                    ui.selectable_value(&mut selected, slot, format!("mat{slot}"));
                }
            });
        let response = ui.add_sized([22.0, 22.0], egui::Button::new(""));
        crate::icons::paint(
            ui,
            crate::icons::Icon::Gear,
            response.rect.shrink(3.0),
            ui.visuals().text_color(),
        );
        let response = response.on_hover_text(crate::localization::tr("设置"));
        let popup = ui.make_persistent_id("model_material_settings");
        if response.clicked() {
            egui::Popup::toggle_id(ui.ctx(), popup);
        }
        let material = &mut self.model.materials[self.slot];
        let previous = (material.opaque, material.cull_back);
        crate::egui_compat::popup_below_widget(
            ui,
            popup,
            &response,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut material.opaque,
                        false,
                        crate::localization::tr("透明"),
                    );
                    ui.selectable_value(
                        &mut material.opaque,
                        true,
                        crate::localization::tr("不透明"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut material.cull_back,
                        false,
                        crate::localization::tr("双面"),
                    );
                    ui.selectable_value(
                        &mut material.cull_back,
                        true,
                        crate::localization::tr("单面"),
                    );
                });
            },
        );
        if previous != (material.opaque, material.cull_back) {
            self.stamp = None;
        }
        (selected != self.slot).then_some(selected)
    }

    pub(crate) fn wire_controls(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(crate::localization::tr("线框"));
                if ui.checkbox(&mut self.wire, "Model").changed() {
                    self.stamp = None;
                }
                ui.checkbox(&mut self.image_wire, "Image");
                if ui.color_edit_button_srgb(&mut self.color).changed() {
                    self.stamp = None;
                }
            });
            ui.horizontal(|ui| {
                let label = if crate::localization::language_index() == 2 {
                    "UV Borders"
                } else {
                    crate::localization::tr("边界")
                };
                ui.label(label);
                if ui.checkbox(&mut self.model_border, "Model").changed() {
                    self.stamp = None;
                }
                ui.checkbox(&mut self.image_border, "Image");
                if ui.color_edit_button_srgb(&mut self.border_color).changed() {
                    self.stamp = None;
                }
            });
        });
    }
    pub(crate) fn paint_uv_overlay(&self, painter: &egui::Painter, rect: egui::Rect) {
        let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect));
        // Draw all wire edges first, then UV borders, including overlapping islands.
        for border in [false, true] {
            if (border && !self.image_border) || (!border && !self.image_wire) {
                continue;
            }
            let rgb = if border {
                self.border_color
            } else {
                self.color
            };
            let width = if border && self.image_wire { 3. } else { 1. };
            let stroke = egui::Stroke::new(
                width / painter.ctx().pixels_per_point(),
                Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
            );
            for (index, t) in self
                .model
                .triangles
                .iter()
                .enumerate()
                .filter(|(_, t)| self.accepts_slot(t.material))
            {
                let points = t.uv.map(|uv| {
                    egui::pos2(
                        rect.left() + uv[0] * rect.width(),
                        rect.top() + (1. - uv[1]) * rect.height(),
                    )
                });
                for (edge, (a, b)) in [(1, 2), (2, 0), (0, 1)].into_iter().enumerate() {
                    if !border || self.boundary_edges[index][edge] {
                        painter.line_segment([points[a], points[b]], stroke);
                    }
                }
            }
        }
    }
    pub(crate) fn uv_image(&self, w: u32, h: u32) -> image::RgbaImage {
        let mut image = image::RgbaImage::new(w, h);
        for t in self
            .model
            .triangles
            .iter()
            .filter(|t| self.accepts_slot(t.material))
        {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let a = [t.uv[a][0] * w as f32, (1. - t.uv[a][1]) * h as f32];
                let b = [t.uv[b][0] * w as f32, (1. - t.uv[b][1]) * h as f32];
                let d = [b[0] - a[0], b[1] - a[1]];
                let mut lo = 0_f32;
                let mut hi = 1_f32;
                for axis in 0..2 {
                    let limit = if axis == 0 { w } else { h } as f32;
                    if d[axis].abs() < 1e-12 {
                        if a[axis] < 0. || a[axis] > limit {
                            hi = -1.;
                        }
                    } else {
                        let x = -a[axis] / d[axis];
                        let y = (limit - a[axis]) / d[axis];
                        lo = lo.max(x.min(y));
                        hi = hi.min(x.max(y));
                    }
                }
                if lo > hi || w == 0 || h == 0 {
                    continue;
                }
                let point = |t: f32| {
                    [
                        (a[0] + d[0] * t).floor().clamp(0., (w - 1) as f32) as i32,
                        (a[1] + d[1] * t).floor().clamp(0., (h - 1) as f32) as i32,
                    ]
                };
                let [mut x, mut y] = point(lo);
                let [ex, ey] = point(hi);
                let dx = (ex - x).abs();
                let dy = -(ey - y).abs();
                let sx = if x < ex { 1 } else { -1 };
                let sy = if y < ey { 1 } else { -1 };
                let mut err = dx + dy;
                loop {
                    image.put_pixel(x as u32, y as u32, image::Rgba([0, 0, 0, 255]));
                    if x == ex && y == ey {
                        break;
                    }
                    let e = 2 * err;
                    if e >= dy {
                        err += dy;
                        x += sx;
                    }
                    if e <= dx {
                        err += dx;
                        y += sy;
                    }
                }
            }
        }
        image
    }
    fn accepts_slot(&self,slot:usize)->bool {slot==self.slot||self.shared_slots.contains(&slot)}
    pub(crate) fn share_texture(&mut self,slots:&[usize],image:&image::RgbaImage){
        self.shared_slots=slots.to_vec();
        let texture=Arc::new(image.clone());
        for &slot in slots {
            if let Some(material)=self.model.materials.get_mut(slot){
                material.texture=Some(texture.clone());material.color=[255;4];material.pf=None;
                material.scale=[1.;2];material.offset=[0.;2];
            }
        }
        self.stamp=None;
    }
    pub(crate) fn bind_texture(&mut self, image: &image::RgbaImage) {
        self.bind_slot_texture(self.slot,image);
    }
    pub(crate) fn bind_slot_texture(&mut self, slot:usize, image: &image::RgbaImage) {
        let Some(material) = self.model.materials.get_mut(slot) else {return;};
        material.texture = Some(Arc::new(image.clone()));
        material.color = [255; 4];
        material.pf = None;
        material.scale = [1.; 2];
        material.offset = [0.; 2];
        self.stamp = None;
    }

    pub(crate) fn slot_texture(&self, slot: usize) -> Option<Arc<image::RgbaImage>> {
        self.model
            .materials
            .get(slot)
            .and_then(|material| material.texture.clone())
    }
    pub(crate) fn has_slot(&self,slot:usize)->bool {self.model.materials.get(slot).is_some()}

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        image: &image::RgbaImage,
        revision: u64,
        pan: bool,
    ) -> (egui::Response, Vec<Option<[f32; 2]>>) {
        let (rect, response) = ui.allocate_exact_size(
            ui.available_size().max(egui::vec2(1., 1.)),
            egui::Sense::click_and_drag(),
        );
        let delta = ui.input(|i| i.pointer.delta());
        let rotate = !pan && ui.input(|i| i.modifiers.ctrl && !i.modifiers.alt);
        if response.dragged_by(egui::PointerButton::Secondary)
            || (rotate && response.dragged_by(egui::PointerButton::Primary))
        {
            self.camera.rotate(delta);
        }
        if response.dragged_by(egui::PointerButton::Middle)
            || (pan && response.dragged_by(egui::PointerButton::Primary))
        {
            self.camera.pan += delta;
        }
        if (pan || rotate) && response.hovered() {
            let cursor = if response.dragged_by(egui::PointerButton::Primary) {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            };
            ui.output_mut(|o| {
                o.cursor_icon = cursor;
            });
        }
        if response.hovered() {
            let next = (self.camera.zoom * (ui.input(|i| i.smooth_scroll_delta.y) * 0.002).exp())
                .clamp(0.01, 64.);
            if let Some(pointer) = response.hover_pos() {
                self.camera.pan = zoom_pan(
                    self.camera.pan,
                    pointer - rect.center(),
                    next / self.camera.zoom,
                );
            }
            self.camera.zoom = next;
        }
        let factor = (1400. / rect.width().max(rect.height())).min(1.);
        let size = [
            (rect.width() * factor).ceil().max(1.) as usize,
            (rect.height() * factor).ceil().max(1.) as usize,
        ];
        let pose = [
            self.camera.yaw,
            self.camera.pitch,
            self.camera.zoom,
            self.camera.pan.x,
            self.camera.pan.y,
        ]
        .map(f32::to_bits);
        let stamp = (revision, size, pose, self.slot);
        if self.stamp != Some(stamp) {
            self.bind_texture(image);
            let pan = egui::vec2(
                self.camera.pan.x * size[0] as f32 / rect.width(),
                self.camera.pan.y * size[1] as f32 / rect.height(),
            );
            let pixels = render_raw_edges(
                &self.model,
                size,
                self.camera.yaw,
                self.camera.pitch,
                self.camera.zoom,
                pan,
                1.,
                if self.wire { "overlay" } else { "solid" },
                1.,
                self.color,
                None,
                self.model_border.then_some((
                    self.boundary_edges.as_slice(),
                    self.border_color,
                    if self.wire { 3. } else { 1. },
                )),
                true,
            );
            self.texture = Some(ui.ctx().load_texture(
                "model_paint_composite",
                pixels,
                egui::TextureOptions::LINEAR,
            ));
            self.stamp = Some(stamp);
        }
        // The editor paints its selected checker/custom background underneath.
        // Keep the cached model image transparent instead of covering that background.
        if let Some(texture) = &self.texture {
            ui.painter().image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        let mut hits = Vec::new();
        if !pan
            && !rotate
            && (response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down())
                || response.clicked_by(egui::PointerButton::Primary))
        {
            if let Some(end) = response.interact_pointer_pos() {
                let delta = if response.drag_started_by(egui::PointerButton::Primary)
                    || response.clicked_by(egui::PointerButton::Primary)
                {
                    egui::Vec2::ZERO
                } else {
                    delta
                };
                let start = end - delta;
                let count = delta.length().ceil().clamp(1., 256.) as usize;
                for i in 1..=count {
                    hits.push(self.hit(rect, start + delta * (i as f32 / count as f32)));
                }
            }
        }
        (response, hits)
    }

    fn hit(&self, rect: egui::Rect, pointer: egui::Pos2) -> Option<[f32; 2]> {
        self.hit_triangle(rect, pointer).map(|(_, uv)| uv)
    }

    fn project(&self, rect: egui::Rect, p: [f32; 3]) -> [f32; 3] {
        let scale = rect.width().min(rect.height()) * 0.75 * self.camera.zoom;
        let x = p[0] * self.camera.yaw.cos() + p[2] * self.camera.yaw.sin();
        let z = -p[0] * self.camera.yaw.sin() + p[2] * self.camera.yaw.cos();
        let y = p[1] * self.camera.pitch.cos() - z * self.camera.pitch.sin();
        let z = p[1] * self.camera.pitch.sin() + z * self.camera.pitch.cos();
        [
            rect.center().x + x * scale + self.camera.pan.x,
            rect.center().y - y * scale + self.camera.pan.y,
            z,
        ]
    }

    pub(crate) fn brush_outline(
        &self,
        rect: egui::Rect,
        pointer: egui::Pos2,
        diameter: f32,
        size: (u32, u32),
        square: bool,
    ) -> Vec<egui::Pos2> {
        let Some((index, uv)) = self.hit_triangle(rect, pointer) else {
            return vec![];
        };
        let t = &self.model.triangles[index];
        let [a, b, c] = t.uv;
        let cross = |a: [f32; 2], b: [f32; 2]| a[0] * b[1] - a[1] * b[0];
        let ab = [b[0] - a[0], b[1] - a[1]];
        let ac = [c[0] - a[0], c[1] - a[1]];
        let determinant = cross(ab, ac);
        if determinant.abs() < 1e-12 || size.0 == 0 || size.1 == 0 {
            return vec![];
        }
        let samples = if square { 4 } else { 64 };
        (0..samples)
            .map(|i| {
                let offset = if square {
                    [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]][i]
                } else {
                    let angle = i as f32 * std::f32::consts::TAU / samples as f32;
                    [angle.cos(), angle.sin()]
                };
                let q = [
                    uv[0] + offset[0] * diameter / (2. * size.0 as f32) - a[0],
                    uv[1] + offset[1] * diameter / (2. * size.1 as f32) - a[1],
                ];
                let v = cross(q, ac) / determinant;
                let w = cross(ab, q) / determinant;
                let point = std::array::from_fn(|axis| {
                    t.points[0][axis] * (1. - v - w) + t.points[1][axis] * v + t.points[2][axis] * w
                });
                let p = self.project(rect, point);
                egui::pos2(p[0], p[1])
            })
            .collect()
    }

    fn hit_triangle(&self, rect: egui::Rect, pointer: egui::Pos2) -> Option<(usize, [f32; 2])> {
        let mut nearest = f32::NEG_INFINITY;
        let mut hit = None;
        for (index, triangle) in self.model.triangles.iter().enumerate() {
            let points = triangle.points.map(|p| self.project(rect, p));
            let edge = |a: [f32; 3], b: [f32; 3], p: [f32; 2]| {
                (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
            };
            let area = edge(points[0], points[1], [points[2][0], points[2][1]]);
            if area.abs() < 1e-6
                || (area < 0.0
                    && self
                        .model
                        .materials
                        .get(triangle.material)
                        .is_some_and(|material| material.cull_back))
            {
                continue;
            }
            let weights = [(1, 2), (2, 0), (0, 1)]
                .map(|(a, b)| edge(points[a], points[b], [pointer.x, pointer.y]) / area);
            if weights.iter().any(|w| *w < 0.) {
                continue;
            }
            let z = (0..3).map(|i| weights[i] * points[i][2]).sum();
            if z > nearest {
                nearest = z;
                hit = (self.accepts_slot(triangle.material)).then(|| {
                    (
                        index,
                        std::array::from_fn(|axis| {
                            (0..3).map(|i| weights[i] * triangle.uv[i][axis]).sum()
                        }),
                    )
                });
            }
        }
        hit
    }
}

// Pair endpoints using both geometry and UVs: shared geometric edges with
// different UV coordinates remain visible seams. Material borders stay visible.
fn uv_boundary_edges(triangles: &[Triangle]) -> Vec<[bool; 3]> {
    let bits = |x: f32| if x == 0. { 0 } else { x.to_bits() };
    let key = |t: &Triangle, a: usize, b: usize| {
        let vertex = |i: usize| {
            [
                bits(t.points[i][0]),
                bits(t.points[i][1]),
                bits(t.points[i][2]),
                bits(t.uv[i][0]),
                bits(t.uv[i][1]),
            ]
        };
        let a = vertex(a);
        let b = vertex(b);
        (t.material, if a < b { [a, b] } else { [b, a] })
    };
    let side = |t: &Triangle, a: usize, b: usize| {
        let c = 3 - a - b;
        let u = t.uv[a];
        let v = t.uv[b];
        let w = t.uv[c];
        let cross = (v[0] as f64 - u[0] as f64) * (w[1] as f64 - u[1] as f64)
            - (v[1] as f64 - u[1] as f64) * (w[0] as f64 - u[0] as f64);
        // Orient by UV endpoints consistently; folded/stacked UV faces on the
        // same side of an edge must retain the visible outline.
        if u[0].total_cmp(&v[0]).then(u[1].total_cmp(&v[1])).is_lt() {
            cross
        } else {
            -cross
        }
    };
    let mut counts = HashMap::<_, Vec<f64>>::new();
    for t in triangles {
        for (a, b) in [(1, 2), (2, 0), (0, 1)] {
            counts.entry(key(t, a, b)).or_default().push(side(t, a, b));
        }
    }
    triangles
        .iter()
        .map(|t| {
            [(1, 2), (2, 0), (0, 1)].map(|(a, b)| {
                let sides = &counts[&key(t, a, b)];
                !(sides.len() == 2 && sides[0] * sides[1] < 0.)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn painting_mirror_preserves_imported_front_winding_and_vertex_uv_pairs() {
        let original=Triangle{colors:[[1.0;4];3],uv2:[[0.0;2];3],points:[[-0.5,-0.5,0.0],[0.0,0.5,0.0],[0.5,-0.5,0.0]],uv:[[0.0,0.0],[0.25,1.0],[1.0,0.0]],material:1};
        let mut triangles=vec![original.clone()];
        mirror_for_painting(&mut triangles);
        let winding=|triangle:&Triangle|{
            let [a,b,c]=triangle.points;
            (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
        };
        assert_eq!(winding(&triangles[0]).signum(),winding(&original).signum());
        assert_eq!(triangles[0].material,original.material);
        for (new,old) in [(0,0),(1,2),(2,1)] {
            let [x,y,z]=original.points[old];
            assert_eq!(triangles[0].points[new],[-x,y,z]);
            assert_eq!(triangles[0].uv[new],original.uv[old]);
        }
        mirror_for_painting(&mut triangles);
        assert_eq!(triangles[0].points,original.points);
        assert_eq!(triangles[0].uv,original.uv);
    }

    #[test]
    fn model_surface_keeps_alpha_and_does_not_cover_caller_background() {
        let mut surface = Surface {
            model: Model {
                vertex_count: 3,
                triangles: vec![Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
                    points: [[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.0, 0.5, 0.0]],
                    uv: [[0.0; 2]; 3],
                    material: 0,
                }],
                materials: vec![Material::default()],
                warnings: vec![],
            },
            camera: Camera::front(),
            texture: None,
            stamp: None,
            slot: 0, shared_slots:Vec::new(),
            wire: false,
            image_wire: false,
            color: [30, 170, 255],
            model_border: false,
            image_border: false,
            border_color: [30, 255, 80],
            boundary_edges: vec![],
        };
        let ctx = egui::Context::default();
        for alpha in [0, 128] {
            let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, alpha]));
            for background in ["checker", "custom"] {
                let output = crate::egui_compat::run_headless(&ctx,
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(128.0, 128.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        crate::egui_compat::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ctx, |ui| {
                                let area = ui.available_rect_before_wrap();
                                ui.painter().add(crate::static_preview::background_shape(
                                    area,
                                    background,
                                    [12, 34, 56],
                                ));
                                surface.show(ui, &image, alpha as u64, false);
                            });
                    },
                );
                assert!(!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Rect(rect) if rect.fill==Color32::from_gray(40))),"Model must not cover the selected background with fixed gray");
                if background == "checker" {
                    let id = surface.texture.as_ref().unwrap().id();
                    let delta = &output
                        .textures_delta
                        .set
                        .iter()
                        .find(|(texture, _)| **texture == id)
                        .unwrap()
                        .1;
                    let egui::ImageData::Color(pixels) = &delta.last().unwrap().image;
                    assert!(pixels.pixels.iter().any(|pixel| pixel.a() == alpha));
                    assert!(pixels.pixels.iter().any(|pixel| pixel.a() == 0));
                }
            }
            assert_eq!(image.get_pixel(0, 0).0, [255, 0, 0, alpha]);
        }
    }

    #[test]
    fn material_preview_modes_are_per_slot_and_match_paint_hit_culling() {
        let mut surface = Surface {
            model: Model {
                vertex_count: 3,
                triangles: vec![Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
                    points: [[-0.5, -0.5, 0.0], [0.0, 0.5, 0.0], [0.5, -0.5, 0.0]],
                    uv: [[0.0; 2]; 3],
                    material: 0,
                }],
                materials: vec![Material::default(), Material::default()],
                warnings: vec![],
            },
            camera: Camera::front(),
            texture: None,
            stamp: None,
            slot: 0, shared_slots:Vec::new(),
            wire: false,
            image_wire: false,
            color: [30, 170, 255],
            model_border: false,
            image_border: false,
            border_color: [30, 255, 80],
            boundary_edges: vec![],
        };
        let transparent = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 10, 20, 0]));
        surface.bind_texture(&transparent);
        assert_eq!(sample(Some(&surface.model.materials[0]), [0.0; 2]).a(), 0);
        surface.model.materials[0].opaque = true;
        surface.model.materials[0].cull_back = true;
        surface.slot = 1;
        surface.bind_texture(&image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([0, 255, 0, 64]),
        ));
        assert!(!surface.model.materials[1].opaque && !surface.model.materials[1].cull_back);
        assert!(surface.model.materials[0].opaque && surface.model.materials[0].cull_back);
        surface.slot = 0;
        surface.bind_texture(&transparent);
        assert_eq!(sample(Some(&surface.model.materials[0]), [0.0; 2]).a(), 255);
        let render = |model: &Model| {
            render_raw(
                model,
                [64, 64],
                0.0,
                0.0,
                1.0,
                egui::Vec2::ZERO,
                1.0,
                "solid",
                1.0,
            )
        };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(64.0, 64.0));
        assert!(
            render(&surface.model)
                .pixels
                .iter()
                .any(|pixel| pixel.a() == 255)
        );
        assert!(surface.hit(rect, rect.center()).is_some());
        surface.model.triangles[0].points.swap(1, 2);
        assert!(
            render(&surface.model)
                .pixels
                .iter()
                .all(|pixel| pixel.a() == 0)
        );
        assert!(surface.hit(rect, rect.center()).is_none());
        surface.model.materials[0].cull_back = false;
        assert!(
            render(&surface.model)
                .pixels
                .iter()
                .any(|pixel| pixel.a() == 255)
        );
        assert!(surface.hit(rect, rect.center()).is_some());
        surface.model.materials[0].opaque = false;
        assert!(
            render(&surface.model)
                .pixels
                .iter()
                .all(|pixel| pixel.a() == 0)
        );
        assert_eq!(transparent.get_pixel(0, 0).0, [255, 10, 20, 0]);
    }

    #[test]
    fn folded_uvs_keep_the_shared_outline() {
        let a = Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
            points: [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.]],
            uv: [[0., 0.], [1., 0.], [1., 1.]],
            material: 0,
        };
        let b = Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
            points: [[0., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
            uv: [[0., 0.], [1., 1.], [1., 0.]],
            material: 0,
        };
        assert_eq!(uv_boundary_edges(&[a, b]), vec![[true; 3], [true; 3]]);
    }

    #[test]
    fn uv_boundaries_hide_diagonals_and_keep_seams_and_material_borders() {
        let first = Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
            points: [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.]],
            uv: [[0., 0.], [1., 0.], [1., 1.]],
            material: 0,
        };
        let mut second = Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
            points: [[0., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
            uv: [[0., 0.], [1., 1.], [0., 1.]],
            material: 0,
        };
        assert_eq!(
            uv_boundary_edges(&[first.clone(), second.clone()]),
            vec![[true, false, true], [true, true, false]]
        );
        second.uv[0] = [0.2, 0.];
        assert_eq!(
            uv_boundary_edges(&[first.clone(), second.clone()]),
            vec![[true; 3], [true; 3]]
        );
        second.uv[0] = [0., 0.];
        second.material = 1;
        assert_eq!(
            uv_boundary_edges(&[first, second]),
            vec![[true; 3], [true; 3]]
        );
    }

    #[test]
    fn ctrl_left_drag_rotates_without_painting_while_alt_keeps_color_hits() {
        for modifiers in [
            egui::Modifiers::CTRL,
            egui::Modifiers::ALT,
            egui::Modifiers {
                ctrl: true,
                alt: true,
                ..Default::default()
            },
        ] {
            let mut surface = Surface {
                model_border: false,
                image_border: false,
                border_color: [30, 255, 80],
                boundary_edges: vec![],
                model: Model {
                    vertex_count: 3,
                    triangles: vec![Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
                        points: [[-1., -1., 0.], [1., -1., 0.], [0., 1., 0.]],
                        uv: [[0., 0.], [1., 0.], [0.5, 1.]],
                        material: 0,
                    }],
                    materials: vec![Material::default()],
                    warnings: vec![],
                },
                camera: Camera::front(),
                texture: None,
                stamp: None,
                slot: 0, shared_slots:Vec::new(),
                wire: false,
                image_wire: false,
                color: [30, 170, 255],
            };
            let image = image::RgbaImage::from_pixel(4, 4, image::Rgba([255; 4]));
            let ctx = egui::Context::default();
            let mut frame = |events, modifiers| {
                let mut hits = vec![];
                let _ = crate::egui_compat::run_headless(&ctx,
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(400., 400.),
                        )),
                        focused: true,
                        events: std::iter::once(egui::Event::ModifiersChanged(modifiers)).chain(events).collect(),
                        ..Default::default()
                    },
                    |ctx| {
                        crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                            hits = surface.show(ui, &image, 0, false).1;
                        });
                    },
                );
                (
                    [surface.camera.yaw, surface.camera.pitch],
                    surface.camera.pan,
                    hits,
                )
            };
            let start = egui::pos2(200., 200.);
            let end = start + egui::vec2(20., 15.);
            let button = |pos, pressed, modifiers| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers,
            };
            frame(vec![], egui::Modifiers::NONE);
            let (_, _, pressed) = frame(
                vec![
                    egui::Event::PointerMoved(start),
                    button(start, true, modifiers),
                ],
                modifiers,
            );
            let (angles, pan, hits) = frame(vec![egui::Event::PointerMoved(end)], modifiers);
            assert_eq!(pan, egui::Vec2::ZERO);
            if modifiers.alt {
                assert_eq!(angles, [0., 0.]);
                assert!(pressed.iter().any(Option::is_some));
                assert!(hits.iter().any(Option::is_some));
            } else {
                assert!(pressed.is_empty() && hits.is_empty());
                assert!((angles[0] - 0.2).abs() < 1e-5 && (angles[1] - 0.15).abs() < 1e-5);
            }
            frame(vec![button(end, false, modifiers)], modifiers);
            let (same, _, hits) = frame(
                vec![button(end, true, egui::Modifiers::NONE)],
                egui::Modifiers::NONE,
            );
            assert_eq!(same, angles);
            assert!(hits.iter().any(Option::is_some));
            frame(
                vec![button(end, false, egui::Modifiers::NONE)],
                egui::Modifiers::NONE,
            );
        }
    }

    #[test]
    fn space_left_drag_pans_without_painting_then_left_click_paints_again() {
        let mut surface = Surface {
            model_border: false,
            image_border: false,
            border_color: [30, 255, 80],
            boundary_edges: vec![],
            model: Model {
                vertex_count: 3,
                triangles: vec![Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
                    points: [[-1., -1., 0.], [1., -1., 0.], [0., 1., 0.]],
                    uv: [[0., 0.], [1., 0.], [0.5, 1.]],
                    material: 0,
                }],
                materials: vec![Material::default()],
                warnings: vec![],
            },
            camera: Camera::front(),
            texture: None,
            stamp: None,
            slot: 0, shared_slots:Vec::new(),
            wire: false,
            image_wire: false,
            color: [30, 170, 255],
        };
        let texture = image::RgbaImage::from_pixel(4, 4, image::Rgba([255; 4]));
        let ctx = egui::Context::default();
        let mut frame = |events| {
            let mut hits = vec![];
            let _ = crate::egui_compat::run_headless(&ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400., 400.),
                    )),
                    focused: true,
                    events,
                    ..Default::default()
                },
                |ctx| {
                    crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                        let pan = ui.input(|i| i.key_down(egui::Key::Space));
                        hits = surface.show(ui, &texture, 0, pan).1;
                    });
                },
            );
            (surface.camera.pan, hits)
        };
        let start = egui::pos2(200., 200.);
        let end = start + egui::vec2(20., 15.);
        let pointer = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let space = |pressed| egui::Event::Key {
            key: egui::Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![]);
        assert!(
            frame(vec![
                space(true),
                egui::Event::PointerMoved(start),
                pointer(start, true)
            ])
            .1
            .is_empty()
        );
        let (pan, hits) = frame(vec![egui::Event::PointerMoved(end)]);
        assert!(hits.is_empty());
        assert_eq!(pan, egui::vec2(20., 15.));
        assert!(frame(vec![pointer(end, false)]).1.is_empty());
        frame(vec![space(false)]);
        let (unchanged, hits) = frame(vec![pointer(end, true)]);
        assert_eq!(unchanged, pan);
        assert!(hits.iter().any(Option::is_some));
        frame(vec![pointer(end, false)]);
    }

    #[test]
    #[ignore = "Set UYAV_PAINT_MODEL to a local FBX model"]
    fn real_fbx_opens_as_a_texture_paint_surface() {
        let path = PathBuf::from(std::env::var_os("UYAV_PAINT_MODEL").unwrap());
        let mut surface = Surface::load(&path).unwrap();
        assert!(!surface.model.triangles.is_empty());
        assert!(
            surface
                .model
                .triangles
                .iter()
                .flat_map(|t| t.uv)
                .flatten()
                .all(f32::is_finite)
        );
        let ctx = egui::Context::default();
        let texture = image::RgbaImage::from_pixel(16, 16, image::Rgba([40, 180, 100, 255]));
        let _ = crate::egui_compat::run_headless(&ctx, egui::RawInput::default(), |ctx| {
            crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                surface.show(ui, &texture, 1, false);
            });
        });
        assert!(surface.texture.is_some());
    }

    #[test]
    fn painting_hits_the_visible_material_and_interpolates_uv() {
        let triangle = |z, material| Triangle {colors:[[1.0;4];3],uv2:[[0.0;2];3],
            points: [[-0.5, -0.5, z], [0.5, -0.5, z], [0., 0.5, z]],
            uv: [[0., 0.], [1., 0.], [0.5, 1.]],
            material,
        };
        let mut surface = Surface {
            model_border: false,
            image_border: false,
            border_color: [30, 255, 80],
            boundary_edges: vec![],
            model: Model {
                vertex_count: 6,
                triangles: vec![triangle(0., 0), triangle(0.2, 1)],
                materials: vec![Material::default(); 2],
                warnings: vec![],
            },
            camera: Camera::front(),
            texture: None,
            stamp: None,
            slot: 0, shared_slots:Vec::new(),
            wire: false,
            image_wire: false,
            color: [30, 170, 255],
        };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400., 400.));
        assert!(surface.hit(rect, rect.center()).is_none());
        surface.slot = 1;
        let uv = surface.hit(rect, rect.center()).unwrap();
        assert!((uv[0] - 0.5).abs() < 1e-5 && (uv[1] - 0.5).abs() < 1e-5);
        assert!(surface.hit(rect, rect.min).is_none());
        surface.model.triangles.reverse();
        assert_eq!(surface.hit(rect, rect.center()), Some(uv));
        let bounds = |points: Vec<egui::Pos2>| {
            assert_eq!(points.len(), 64);
            egui::Rect::from_points(&points).size()
        };
        let small = bounds(surface.brush_outline(rect, rect.center(), 8., (64, 64), false));
        surface.camera.zoom = 2.;
        let zoomed = bounds(surface.brush_outline(rect, rect.center(), 8., (64, 64), false));
        assert!((zoomed.x - 2. * small.x).abs() < 1e-4);
        assert!((zoomed.y - 2. * small.y).abs() < 1e-4);
        let wider = bounds(surface.brush_outline(rect, rect.center(), 16., (64, 64), false));
        assert!((wider.x - 2. * zoomed.x).abs() < 1e-4);
        assert!((wider.y - 2. * zoomed.y).abs() < 1e-4);
        surface.camera.zoom = 1.;
        surface.camera.yaw = 0.6;
        let tilted = bounds(surface.brush_outline(rect, rect.center(), 8., (64, 64), false));
        assert!((tilted.x - small.x * 0.6_f32.cos()).abs() < 1e-4);
        assert!((tilted.y - small.y).abs() < 1e-4);
        assert!(
            surface
                .brush_outline(rect, rect.min, 8., (64, 64), false)
                .is_empty()
        );
    }
}
