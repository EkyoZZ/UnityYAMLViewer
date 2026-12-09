use super::super::{Sprite, sprite_outline};
use super::{Document, Editor, FileState, Mode, NEXT_ID, Ordering, atlas, read};
use crate::asset_viewer::{CanvasTexture, Channel, ImageCanvas};
use crate::localization::tr;
use eframe::egui;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};

#[derive(Default)]
pub(in crate::asset_viewer) struct Workspace {
    tabs: HashMap<PathBuf, Preview>,
    editors: Vec<(egui::Id, Editor)>,
}

impl Workspace {
    pub(in crate::asset_viewer) fn new_atlas(&mut self, ctx: &egui::Context) {
        let mut editor = Editor {
            open: true,
            mode: Mode::Atlas,
            files_initialized: true,
            ..Default::default()
        };
        editor.project.baseline = Some(Document::capture(&editor));
        self.open_editor(editor, ctx);
    }

    fn open_editor(&mut self, editor: Editor, ctx: &egui::Context) {
        let id = egui::Id::new((
            "atlas_project_editor",
            NEXT_ID.fetch_add(1, Ordering::Relaxed),
        ));
        self.editors.push((id, editor));
        crate::native_window::wake(ctx, id);
    }

    pub(in crate::asset_viewer) fn show_editors(&mut self, ctx: &egui::Context) {
        self.editors.retain_mut(|(id, editor)| {
            editor.show_window(ctx, None, *id);
            editor.active()
        });
    }

    pub(in crate::asset_viewer) fn forget(&mut self, path: &Path) {
        self.tabs.remove(path);
    }

    pub(in crate::asset_viewer) fn show_tab(
        &mut self,
        ui: &mut egui::Ui,
        path: &Path,
        default_fit: bool,
    ) {
        let preview = self
            .tabs
            .entry(path.to_owned())
            .or_insert_with(|| Preview::new(path, ui.ctx(), default_fit));
        preview.poll();
        let edit = ui
            .horizontal_wrapped(|ui| {
                ui.heading(path.file_name().unwrap_or_default().to_string_lossy());
                ui.add_enabled(preview.loaded.is_some(), egui::Button::new(tr("编辑图集")))
                    .clicked()
            })
            .inner;
        preview.show(ui);
        if edit && let Some((doc, bytes)) = &preview.loaded {
            let path = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
            if let Some((id, editor)) = self
                .editors
                .iter_mut()
                .find(|(_, e)| e.project.path.as_ref() == Some(&path))
            {
                editor.open = true;
                crate::native_window::wake(ui.ctx(), *id);
            } else {
                let mut editor = doc.editor();
                editor.project = FileState {
                    path: Some(path),
                    disk: Some(bytes.clone()),
                    baseline: Some(doc.clone()),
                    confirm_discard: false,
                };
                self.open_editor(editor, ui.ctx());
            }
        }
    }
}

enum Event {
    Loaded(Document, Arc<[u8]>),
    Rendered(Arc<image::RgbaImage>, egui::ColorImage, Vec<Sprite>),
    ChannelRendered(egui::ColorImage, Channel),
    Failed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::has_unsaved_changes;

    fn draw_editors(
        ctx: &egui::Context,
        workspace: &mut Workspace,
        events: Vec<egui::Event>,
    ) -> HashMap<String, egui::Pos2> {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400., 900.));
        let out = crate::egui_compat::run_headless(&ctx,
            egui::RawInput {
                events,
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| workspace.show_editors(ctx),
        );
        out.shapes.clone()
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.job.text.clone(), t.pos + t.galley.size() * 0.5))
                }
                _ => None,
            })
            .collect::<HashMap<_, _>>()
    }

    #[test]
    fn unsaved_atlas_close_can_be_cancelled_or_confirmed_in_the_editor() {
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(true);
        egui_extras::install_image_loaders(&ctx);
        let mut workspace = Workspace::default();
        workspace.new_atlas(&ctx);
        let id = workspace.editors[0].0;
        workspace.editors[0].1.atlas.spacing = 9;
        let click = |workspace: &mut Workspace, pos| {
            for pressed in [true, false] {
                draw_editors(
                    &ctx,
                    workspace,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        for confirm in [false, true] {
            draw_editors(&ctx, &mut workspace, vec![]);
            let labels = draw_editors(&ctx, &mut workspace, vec![]);
            let title_y = labels[tr("制作图集")].y;
            let rect = ctx.memory(|m| m.area_rect(id).unwrap());
            click(
                &mut workspace,
                egui::pos2(rect.right() - (title_y - rect.top()), title_y),
            );
            assert!(workspace.editors[0].1.project.confirm_discard);
            draw_editors(&ctx, &mut workspace, vec![]);
            let modal = draw_editors(&ctx, &mut workspace, vec![]);
            let cancel = modal[tr("取消")];
            let discard = modal[tr("放弃修改")];
            assert!(cancel.x < discard.x);
            click(&mut workspace, if confirm { discard } else { cancel });
            if !confirm {
                assert!(!workspace.editors[0].1.project.confirm_discard);
                assert_eq!(workspace.editors[0].1.atlas.spacing, 9);
            }
        }
        assert!(workspace.editors.is_empty());
    }

    #[test]
    fn export_dialogs_cancel_or_run_one_write_and_show_the_report_once() {
        use std::sync::atomic::AtomicUsize;
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(true);
        egui_extras::install_image_loaders(&ctx);
        let mut workspace = Workspace::default();
        workspace.new_atlas(&ctx);
        let writes = Arc::new(AtomicUsize::new(0));
        let message = "atlas.png\natlas.tpsheet";
        let click = |workspace: &mut Workspace, pos| {
            for pressed in [true, false] {
                draw_editors(
                    &ctx,
                    workspace,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        for overwrite in [false, true] {
            let writes = writes.clone();
            workspace.editors[0].1.export_state.queue(
                &ctx,
                Mode::Atlas,
                Some("atlas.tpsheet".into()),
                move || {
                    writes.fetch_add(1, Ordering::SeqCst);
                    Ok(message.to_owned())
                },
            );
            draw_editors(&ctx, &mut workspace, vec![]);
            let modal = draw_editors(&ctx, &mut workspace, vec![]);
            assert!(modal[tr("取消")].x < modal[tr("覆盖")].x);
            click(
                &mut workspace,
                modal[tr(if overwrite { "覆盖" } else { "取消" })],
            );
            if !overwrite {
                assert!(!workspace.editors[0].1.export_state.has_dialog());
            }
        }
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while workspace.editors[0].1.export_state.running() {
            assert!(std::time::Instant::now() < until);
            draw_editors(&ctx, &mut workspace, vec![]);
            std::thread::yield_now();
        }
        draw_editors(&ctx, &mut workspace, vec![]);
        let modal = draw_editors(&ctx, &mut workspace, vec![]);
        assert!(modal.contains_key(tr("图集导出完成")));
        assert!(modal.contains_key(message));
        assert_eq!(writes.load(Ordering::SeqCst), 1);
        click(&mut workspace, modal[tr("确定")]);
        assert!(!draw_editors(&ctx, &mut workspace, vec![]).contains_key(tr("图集导出完成")));
        assert_eq!(workspace.editors[0].1.message, message);
    }

    #[test]
    fn standalone_window_has_atlas_controls_and_only_rgba_or_alpha() {
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(true);
        egui_extras::install_image_loaders(&ctx);
        let mut workspace = Workspace::default();
        workspace.new_atlas(&ctx);
        assert!(workspace.editors[0].1.files.is_empty());
        workspace.editors[0].1.files.push(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/default_icons/file_icon_32.png"),
        );
        let mut draw = |events| draw_editors(&ctx, &mut workspace, events);
        draw(vec![]);
        let labels = draw(vec![]);
        let save = labels[tr("保存工程")];
        assert!(labels[tr("另存为")].x > save.x);
        assert!(labels[tr("排布算法")].y > save.y);
        assert!(
            labels[tr("导出的 .tpsheet 仅支持 Unity 的 TexturePacker Importer。")].x
                > labels[tr("图集预览")].x
        );
        assert!(!labels.contains_key(tr("拆分序列")) && !labels.contains_key(tr("制作序列")));
        assert!(labels.contains_key(tr("移除")));
        assert!(!labels.contains_key("↑") && !labels.contains_key("↓"));
        let pos = labels["RGBA"];
        assert!(pos.x > labels[tr("适应窗口")].x);
        for next in ["A", "RGBA"] {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            draw(vec![egui::Event::PointerMoved(pos), button(true)]);
            draw(vec![button(false)]);
            assert!(draw(vec![]).contains_key(next));
        }
        assert!(!labels.contains_key("不限制"));
        assert!(!labels.contains_key(tr("启用凹多边形")));
        for (upper, lower) in [
            ("最小宽", "最小高"),
            ("最小高", "最大宽"),
            ("最大宽", "最大高"),
        ] {
            assert!(labels[tr(upper)].y < labels[tr(lower)].y);
        }
        let click = |workspace: &mut Workspace, label: &str| {
            let mut labels=draw_editors(&ctx, workspace, vec![]);
            // Taller 0.37 widgets may place later controls below the parameter viewport.
            for _ in 0..5 {
                if labels.contains_key(tr(label)){break;}
                let pos=labels.get(&format!("{}: 1",tr("当前数量"))).copied().unwrap_or(egui::pos2(250.,600.));
                labels=draw_editors(&ctx,workspace,vec![egui::Event::PointerMoved(pos),egui::Event::MouseWheel{unit:egui::MouseWheelUnit::Point,delta:egui::vec2(0.,-180.),phase:egui::TouchPhase::Move,source:egui::MouseWheelSource::Unknown,modifiers:Default::default()}]);
            }
            let pos = *labels.get(tr(label)).unwrap_or_else(||panic!("missing control {label}; visible: {:?}",labels.keys()));
            for pressed in [true, false] {
                draw_editors(&ctx, workspace, vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
            }
        };
        click(&mut workspace, "正方形");
        click(&mut workspace, "4 的倍数");
        workspace.editors[0].1.atlas.algorithm = atlas::Algorithm::Polygon;
        assert!(!workspace.editors[0].1.atlas.allow_concave);
        click(&mut workspace, "启用凹多边形");
        assert!(workspace.editors[0].1.atlas.allow_concave);
        let flags = |options: atlas::Options| {
            (options.premultiply_alpha, options.alpha_bleed, options.clear_transparent_rgb)
        };
        assert_eq!(flags(workspace.editors[0].1.atlas), (false, true, false));
        for (label, expected) in [
            ("减少边缘色晕（Alpha Bleed）", (false, false, false)),
            ("预乘 Alpha", (true, false, false)),
            ("清除透明像素 RGB", (false, false, true)),
            ("减少边缘色晕（Alpha Bleed）", (false, true, false)),
            ("减少边缘色晕（Alpha Bleed）", (false, false, false)),
        ] {
            click(&mut workspace, label);
            assert_eq!(flags(workspace.editors[0].1.atlas), expected, "{label}");
        }
        click(&mut workspace, "移除");
        let options = workspace.editors[0].1.atlas;
        assert!(options.square && !options.multiple_of_four && !options.power_of_two);
        assert!(workspace.editors[0].1.files.is_empty());
        assert_eq!(workspace.editors[0].1.mode, Mode::Atlas);
    }

    #[test]
    fn saved_tab_previews_atlas_and_edit_button_recalls_its_unsaved_editor() {
        let dir = std::env::temp_dir().join(format!("uyatlas-preview-tab-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let source = dir.join("tile.png");
        let path = dir.join("tiles.uyatlas");
        image::RgbaImage::from_pixel(6, 4, image::Rgba([120, 60, 20, 128]))
            .save(&source)
            .unwrap();
        let doc = Document::capture(&Editor {
            atlas: atlas::Options { alpha_bleed: true, ..Default::default() },
            files: vec![source.clone()],
            ..Default::default()
        });
        let mut expected: serde_json::Value = serde_json::from_slice(&doc.encode(&path).unwrap()).unwrap();
        let mut legacy = expected.clone();
        legacy["background"] = serde_json::json!("custom");
        legacy["background_rgb"] = serde_json::json!([19, 71, 153]);
        let original = serde_json::to_vec_pretty(&legacy).unwrap();
        std::fs::write(&path, &original).unwrap();
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(true);
        egui_extras::install_image_loaders(&ctx);
        let mut preview = Preview::new(&path, &ctx, true);
        let timeout = std::time::Duration::from_secs(10);
        // Drive the same two asynchronous notifications the tab normally polls.
        for _ in 0..2 {
            let event = preview.events.recv_timeout(timeout).unwrap();
            preview.apply(event);
        }
        assert_eq!(
            preview.image.as_ref().unwrap().source.dimensions(),
            (16, 16)
        );
        assert_eq!(preview.image.as_ref().unwrap().source[(15, 15)].0, [120, 60, 20, 0]);
        let mut workspace = Workspace::default();
        workspace.tabs.insert(path.clone(), preview);
        let draw = |workspace: &mut Workspace, events| {
            let out = crate::egui_compat::run_headless(&ctx,
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800., 600.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    crate::egui_compat::CentralPanel::default()
                        .show(ctx, |ui| workspace.show_tab(ui, &path, true));
                },
            );
            out.shapes.clone()
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => {
                        Some((t.galley.job.text.clone(), t.pos + t.galley.size() * 0.5))
                    }
                    _ => None,
                })
                .collect::<HashMap<_, _>>()
        };
        let controls = draw(&mut workspace, vec![]);
        let pos = controls[tr("编辑图集")];
        assert!(pos.x > controls["tiles.uyatlas"].x);
        assert!(workspace.editors.is_empty());
        let click = |workspace: &mut Workspace, pos| {
            for pressed in [true, false] {
                draw(
                    workspace,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        assert_eq!(controls[tr("自定义")].y, controls[tr("显示线框")].y);
        assert!(controls[tr("显示线框")].x > controls[tr("自定义")].x);
        assert!(controls.contains_key(&format!(
            "{}: 1 · {} · 16 × 16 px",
            tr("图片数量"),
            tr("MaxRects 自动择优")
        )));
        assert!(controls["RGBA"].y > pos.y);
        click(&mut workspace, controls[tr("显示线框")]);
        assert!(workspace.tabs[&path].wireframe);
        click(&mut workspace, controls[tr("1 : 1")]);
        assert_eq!(workspace.tabs[&path].canvas.zoom, Some(1.0));
        let frame = draw(&mut workspace, vec![]);
        assert!(frame.contains_key("16 × 16 · RGBA 100%"));
        click(&mut workspace, controls["A"]);
        let page = workspace.tabs.get_mut(&path).unwrap();
        page.poll();
        if page.converting {
            let event = page.events.recv_timeout(timeout).unwrap();
            page.apply(event);
        }
        assert!(matches!(page.image.as_ref().unwrap().channel, Channel::A));
        let frame = draw(&mut workspace, vec![]);
        assert!(frame.contains_key("16 × 16 · A 100%"));
        let start = egui::pos2(415., 300.);
        draw(&mut workspace, vec![
            egui::Event::PointerMoved(start),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                delta: egui::vec2(0., 20.),
                modifiers: Default::default(),
            },
        ]);
        assert!(workspace.tabs[&path].canvas.zoom.unwrap() > 1.);
        click(&mut workspace, controls[tr("1 : 1")]);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default(),
        };
        let end = start + egui::vec2(35., 20.);
        let prior_pan = workspace.tabs[&path].canvas.pan;
        draw(&mut workspace, vec![egui::Event::PointerMoved(start), button(start, true)]);
        draw(&mut workspace, vec![egui::Event::PointerMoved(end)]);
        draw(&mut workspace, vec![button(end, false)]);
        assert!((workspace.tabs[&path].canvas.pan - prior_pan).length() > 10.);
        click(&mut workspace, controls[tr("适应窗口")]);
        assert_eq!(workspace.tabs[&path].canvas.pan, egui::Vec2::ZERO);
        assert_eq!(workspace.tabs[&path].canvas.zoom, None);
        click(&mut workspace, pos);
        assert_eq!(workspace.editors.len(), 1);
        draw_editors(&ctx, &mut workspace, vec![]);
        let labels = draw_editors(&ctx, &mut workspace, vec![]);
        let (id, editor) = &workspace.editors[0];
        assert!(!has_unsaved_changes(editor));
        assert!(editor.history.undo.is_empty());
        let rect = ctx.memory(|m| m.area_rect(*id).unwrap());
        let title_y = labels[&editor.project.title()].y;
        let close = egui::pos2(rect.right() - (title_y - rect.top()), title_y);
        for pressed in [true, false] {
            draw_editors(&ctx, &mut workspace, vec![
                egui::Event::PointerMoved(close),
                button(close, pressed),
            ]);
        }
        draw_editors(&ctx, &mut workspace, vec![]);
        assert!(workspace.editors.is_empty());
        draw(&mut workspace, vec![]);
        click(&mut workspace, pos);
        workspace.editors[0].1.atlas.spacing = 13;
        assert!(has_unsaved_changes(&workspace.editors[0].1));
        click(&mut workspace, pos);
        assert_eq!(workspace.editors.len(), 1);
        assert_eq!(workspace.editors[0].1.atlas.spacing, 13);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let editor = &mut workspace.editors[0].1;
        let edited = Document::capture(editor);
        editor.project.save(&path, edited).unwrap();
        expected["packing"]["spacing"] = serde_json::json!(13);
        let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved, expected);
        std::fs::remove_file(source).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}

struct PageImage {
    source: Arc<image::RgbaImage>,
    texture: CanvasTexture,
    sprites: Vec<Sprite>,
    channel: Channel,
}

struct Preview {
    canvas: ImageCanvas,
    fit: bool,
    channel: Channel,
    apply_alpha: bool,
    wireframe: bool,
    converting: bool,
    send: mpsc::Sender<Event>,
    events: mpsc::Receiver<Event>,
    loaded: Option<(Document, Arc<[u8]>)>,
    image: Option<PageImage>,
    error: Option<String>,
}

impl Preview {
    fn new(path: &Path, ctx: &egui::Context, fit: bool) -> Self {
        let path = path.to_owned();
        let ctx = ctx.clone();
        let (sender, events) = mpsc::channel();
        let send = sender.clone();
        std::thread::spawn(move || {
            let work = || -> Result<(), String> {
                let (doc, bytes) = read(&path)?;
                let (files, limits) = doc.inputs();
                // Expose the saved hidden RGB in channel views. RGBA previews use straight alpha.
                let packing = atlas::Options { premultiply_alpha: false, ..doc.packing };
                if send.send(Event::Loaded(doc, bytes)).is_err() {
                    return Ok(());
                }
                ctx.request_repaint();
                if !files.is_empty() {
                    let (sheet, sprites) = atlas::render(&files, packing, &limits)?;
                    let image = Channel::Rgba.image(&sheet, false);
                    let _ = send.send(Event::Rendered(Arc::new(sheet), image, sprites));
                }
                Ok(())
            };
            if let Err(e) = work() {
                let _ = send.send(Event::Failed(e));
            }
            ctx.request_repaint();
        });
        let mut canvas = ImageCanvas::default();
        canvas.reset(fit);
        Self {
            events,
            send: sender,
            canvas,
            fit,
            channel: Channel::Rgba,
            apply_alpha: false,
            wireframe: false,
            converting: false,
            loaded: None,
            image: None,
            error: None,
        }
    }

    fn poll(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.apply(event);
        }
    }

    fn apply(&mut self, event: Event) {
        match event {
            Event::Loaded(doc, bytes) => self.loaded = Some((doc, bytes)),
            Event::Rendered(source, image, sprites) => {
                self.image = Some(PageImage {
                    source,
                    texture: CanvasTexture::new(image),
                    sprites,
                    channel: Channel::Rgba,
                });
            }
            Event::ChannelRendered(image, channel) => {
                if let Some(page) = &mut self.image {
                    page.texture = CanvasTexture::new(image);
                    page.channel = channel;
                }
                self.converting = false;
            }
            Event::Failed(error) => self.error = Some(error),
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        let prior = (self.channel, self.apply_alpha);
        ui.horizontal_wrapped(|ui| {
            let reset = self.canvas.controls(
                ui,
                &mut self.channel,
                &mut self.apply_alpha,
                &mut self.fit,
                self.image.is_some() && !self.converting,
            );
            if reset {
                self.canvas.reset(self.fit);
            }
            ui.checkbox(&mut self.wireframe, tr("显示线框"));
        });
        if let Some((doc, _)) = &self.loaded {
            let mut info = format!(
                "{}: {} · {}",
                tr("图片数量"),
                doc.sources.len(),
                tr(doc.packing.algorithm.label())
            );
            if let Some(page) = &self.image {
                let (w, h) = page.source.dimensions();
                info.push_str(&format!(" · {w} × {h} px"));
            }
            ui.label(info);
            if doc.sources.is_empty() {
                return;
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
            return;
        }
        let Some(page) = &self.image else {
            ui.spinner();
            return;
        };
        if prior != (self.channel, self.apply_alpha) {
            self.converting = true;
            let (source, send, ctx) = (page.source.clone(), self.send.clone(), ui.ctx().clone());
            let (channel, apply_alpha) = (self.channel, self.apply_alpha);
            std::thread::spawn(move || {
                let image = channel.image(&source, apply_alpha);
                let _ = send.send(Event::ChannelRendered(image, channel));
                ctx.request_repaint();
            });
        }
        let (_, response, zoom) = self.canvas.show(
            ui,
            ui.available_size(),
            &page.texture,
            page.channel,
            None,
            |painter, rect| {
                if self.wireframe {
                    let scale = rect.width() / page.source.width() as f32;
                    let stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(90, 180, 240));
                    for sprite in &page.sprites {
                        let [x, y, w, h] = sprite.rect;
                        let cell = egui::Rect::from_min_size(
                            rect.min + egui::vec2(x as f32, y as f32) * scale,
                            egui::vec2(w as f32, h as f32) * scale,
                        );
                        if painter.clip_rect().intersects(cell) {
                            sprite_outline(painter, cell, scale, &sprite.vertices, stroke);
                        }
                    }
                }
            },
        );
        response.on_hover_text_at_pointer(format!("{:.0}%", zoom * 100.0));
    }
}
