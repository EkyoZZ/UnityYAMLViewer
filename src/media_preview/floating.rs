//! One native playback window sharing the tab's existing player.
use super::*;
mod hotkey;
use crate::screen_record::Hotkey;

// 35% transparent: retain 65% of the control background, without fading content.
pub(super) fn backdrop(color: egui::Color32) -> egui::Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    egui::Color32::from_rgba_unmultiplied(r, g, b, 166)
}
pub(super) fn style_controls(ui: &mut egui::Ui) {
    let visuals = ui.visuals_mut();
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = backdrop(widget.bg_fill);
        widget.weak_bg_fill = backdrop(widget.weak_bg_fill);
    }
    visuals.extreme_bg_color = backdrop(visuals.extreme_bg_color);
    visuals.window_fill = backdrop(visuals.window_fill);
    visuals.selection.bg_fill = backdrop(visuals.selection.bg_fill);
}

fn owner_id() -> egui::Id {
    egui::Id::new("floating_media_owner")
}
pub(crate) fn viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("floating_media_player")
}
pub(crate) fn is_window(ctx: &egui::Context) -> bool {
    ctx.viewport_id() == viewport()
}
pub(crate) fn fullscreen_window(ctx: &egui::Context) {
    let now = ctx.input(|input| input.time);
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new(("media_fullscreen", viewport())), true);
        data.insert_temp(egui::Id::new(("media_last_motion", viewport())), now);
    });
    ctx.send_viewport_cmd_to(viewport(), egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(viewport(), egui::ViewportCommand::Fullscreen(true));
    ctx.send_viewport_cmd_to(viewport(), egui::ViewportCommand::Focus);
    ctx.request_repaint_of(viewport());
}
pub(crate) fn owner(ctx: &egui::Context) -> Option<PathBuf> {
    ctx.data(|data| data.get_temp(owner_id()))
}
pub(crate) fn set_source(ctx: &egui::Context, path: &Path) {
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("media_presentation_source"), path.to_owned())
    });
}
pub(crate) fn take_return(ctx: &egui::Context) -> Option<PathBuf> {
    ctx.data_mut(|data| data.remove_temp(egui::Id::new("media_return_tab")))
}
pub(crate) fn take_pause(ctx: &egui::Context) -> Option<PathBuf> {
    ctx.data_mut(|data| data.remove_temp(egui::Id::new("media_floating_pause")))
}
#[derive(Clone,Default)]
struct BossState{path:PathBuf,hidden:bool,resume:bool,fullscreen:bool}
#[derive(Clone)]
struct Geometry{position:egui::Pos2,size:egui::Vec2}
fn boss_id()->egui::Id{egui::Id::new("floating_media_boss_state")}
pub(crate) fn take_boss_action(ctx:&egui::Context)->Option<(PathBuf,bool,bool)>{ctx.data_mut(|data|data.remove_temp(egui::Id::new("floating_media_boss_action")))}
pub(crate) fn boss_resume_state(ctx:&egui::Context,resume:bool){if let Some(mut state)=ctx.data(|data|data.get_temp::<BossState>(boss_id())){state.resume=resume;ctx.data_mut(|data|data.insert_temp(boss_id(),state));}}
fn boss_hidden(ctx:&egui::Context)->bool{ctx.data(|data|data.get_temp::<BossState>(boss_id())).is_some_and(|state|state.hidden)}
fn toggle_boss(ctx:&egui::Context){
    let Some(path)=owner(ctx)else{return;};
    let mut state=ctx.data(|data|data.get_temp::<BossState>(boss_id())).filter(|state|state.path==path).unwrap_or_else(||BossState{path:path.clone(),..Default::default()});
    state.hidden=!state.hidden;
    if state.hidden{
        state.fullscreen=ctx.data(|data|data.get_temp::<bool>(egui::Id::new(("media_fullscreen",viewport())))).unwrap_or(false);
        ctx.data_mut(|data|data.insert_temp(egui::Id::new(("media_fullscreen",viewport())),false));
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::MousePassthrough(false));
        ctx.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_native_passthrough"),false));
        if state.fullscreen{ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Fullscreen(false));}
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Minimized(true));
    }else{
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Minimized(false));
        if let Some(geometry)=ctx.data(|data|data.get_temp::<Geometry>(egui::Id::new("floating_media_geometry"))){
            ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::OuterPosition(geometry.position));
            ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::InnerSize(geometry.size));
        }
        ctx.data_mut(|data|data.insert_temp(egui::Id::new(("media_fullscreen",viewport())),state.fullscreen));
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Fullscreen(state.fullscreen));
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Focus);
    }
    ctx.data_mut(|data|{data.insert_temp(egui::Id::new("floating_media_boss_action"),(path,state.hidden,state.resume));data.insert_temp(boss_id(),state);});
    ctx.request_repaint_of(viewport());
}
fn close_and_pause(ctx: &egui::Context) {
    if let Some(path) = owner(ctx) {
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("media_floating_pause"), path));
    }
    if is_window(ctx) {
        set_fullscreen(ctx, false);
    }
    dismiss(ctx);
    // In particular, never restore or focus the root viewport on this path.
}
pub(crate) fn dismiss(ctx: &egui::Context) {
    hotkey::stop(ctx);
    ctx.data_mut(|data| {
        data.remove::<PathBuf>(owner_id());
        data.remove::<bool>(egui::Id::new("media_minimize_after_detach"));
        data.remove::<Placement>(egui::Id::new("floating_media_placement"));
        data.remove::<bool>(egui::Id::new(("media_fullscreen", viewport())));
        data.remove::<BossState>(boss_id());data.remove::<Geometry>(egui::Id::new("floating_media_geometry"));data.remove::<(PathBuf,bool,bool)>(egui::Id::new("floating_media_boss_action"));
    });
    ctx.request_repaint();
}
fn return_to_tab(ctx: &egui::Context) {
    hotkey::stop(ctx);
    ctx.data_mut(|data|{data.remove::<BossState>(boss_id());data.remove::<Geometry>(egui::Id::new("floating_media_geometry"));data.remove::<(PathBuf,bool,bool)>(egui::Id::new("floating_media_boss_action"));});
    if let Some(path) = owner(ctx) {
        ctx.data_mut(|data| {
            data.remove::<PathBuf>(owner_id());
            data.remove::<Placement>(egui::Id::new("floating_media_placement"));
            data.insert_temp(egui::Id::new("media_return_tab"), path);
        });
    }
    if is_window(ctx) {
        set_fullscreen(ctx, false);
    }
    ctx.send_viewport_cmd_to(
        egui::ViewportId::ROOT,
        egui::ViewportCommand::Minimized(false),
    );
    ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
    ctx.request_repaint_of(egui::ViewportId::ROOT);
}

/// Reserve rendering for the native window, avoiding a second decode/UI pass in the tab.
pub(crate) fn tab_placeholder(ui: &mut egui::Ui, path: &Path) -> bool {
    set_source(ui.ctx(), path);
    if ui.ctx().viewport_id() != egui::ViewportId::ROOT || owner(ui.ctx()).as_deref() != Some(path)
    {
        return false;
    }
    ui.centered_and_justified(|ui| {
        ui.label(crate::localization::tr(if boss_hidden(ui.ctx()){"老板键已最小化并暂停"}else{"已悬浮显示"}));
    });
    true
}

pub(super) fn button(ui: &mut egui::Ui) {
    let response = ui.add_sized([28.0, 28.0], egui::Button::new(""));
    let rect = response.rect.shrink(6.0);
    let color = ui.visuals().text_color();
    ui.painter().rect_stroke(
        rect,
        1.0,
        egui::Stroke::new(1.3_f32, color),
        egui::StrokeKind::Inside,
    );
    ui.painter().rect_filled(
        egui::Rect::from_min_max(rect.center(), rect.max - egui::vec2(2.0, 2.0)),
        0.0,
        color,
    );
    if response
        .on_hover_text(crate::localization::tr("独立窗口播放"))
        .clicked()
    {
        let mut detached = false;
        if is_window(ui.ctx()) {
            set_fullscreen(ui.ctx(), false);
            detached = true;
        } else if let Some(path) = ui
            .ctx()
            .data(|data| data.get_temp::<PathBuf>(egui::Id::new("media_presentation_source")))
        {
            set_fullscreen(ui.ctx(), false);
            ui.ctx().data_mut(|data| data.insert_temp(owner_id(), path));
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            detached = true;
        }
        if detached {
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::new("media_minimize_after_detach"), true)
            });
        }
    }
}

pub(super) fn mode_buttons(ui: &mut egui::Ui) {
    if is_fullscreen(ui.ctx()) {
        return_button(ui);
        button(ui);
    } else if is_window(ui.ctx()) {
        return_button(ui);
        if fullscreen_button(ui, false) {
            set_fullscreen(ui.ctx(), true);
        }
    } else {
        button(ui);
        if fullscreen_button(ui, false) {
            set_fullscreen(ui.ctx(), true);
        }
    }
}

/// A filled curved return arrow shared by fullscreen and floating playback.
pub(super) fn return_button(ui: &mut egui::Ui) {
    let response = ui.add_sized([28.0, 28.0], egui::Button::new(""));
    crate::icons::paint(ui, crate::icons::Icon::Return, response.rect.shrink(5.0), ui.visuals().text_color());
    if response
        .on_hover_text(crate::localization::tr("返回页签播放"))
        .clicked()
    {
        if is_window(ui.ctx()) {
            return_to_tab(ui.ctx());
        } else {
            set_fullscreen(ui.ctx(), false);
        }
    }
}

#[derive(Clone,Debug,PartialEq,serde::Serialize,serde::Deserialize)]
#[serde(default)]
struct WindowSettings { topmost: bool, opacity: f32, passthrough: bool, #[serde(alias="close_hotkey")] boss_hotkey: Hotkey }
impl Default for WindowSettings {
    fn default() -> Self { Self { topmost: false, opacity: 100.0, passthrough: false, boss_hotkey: Hotkey { modifiers: 2, key: 0x51 } } }
}
impl WindowSettings {
    fn passthrough_active(&self)->bool {self.topmost&&self.passthrough}
    fn path()->Result<PathBuf,String>{crate::last_open_dir_config_path().map(|path|path.with_file_name("floating_video.json")).ok_or_else(||"Application settings directory unavailable".into())}
    fn load_from(path:&Path)->Result<Self,String>{
        let mut value:Self=match std::fs::read(path){
            Ok(bytes)=>serde_json::from_slice(&bytes).map_err(|error|error.to_string())?,
            Err(error) if error.kind()==std::io::ErrorKind::NotFound=>Self::default(),
            Err(error)=>return Err(error.to_string()),
        };
        value.opacity=if value.opacity.is_finite(){value.opacity.clamp(20.0,100.0)}else{100.0};
        if !valid_close_hotkey(value.boss_hotkey) { value.boss_hotkey = Self::default().boss_hotkey; }
        Ok(value)
    }
    fn save_to(&self,path:&Path)->Result<(),String>{
        use std::io::Write;
        if let Some(parent)=path.parent(){std::fs::create_dir_all(parent).map_err(|error|error.to_string())?;}
        let temporary=path.with_extension(format!("{}.tmp",std::process::id()));
        let result=(||{
            let mut file=std::fs::File::create(&temporary).map_err(|error|error.to_string())?;
            file.write_all(&serde_json::to_vec_pretty(self).map_err(|error|error.to_string())?).map_err(|error|error.to_string())?;
            file.sync_all().map_err(|error|error.to_string())?;
            drop(file);
            std::fs::rename(&temporary,path).map_err(|error|error.to_string())
        })();
        if result.is_err(){let _=std::fs::remove_file(temporary);}
        result
    }
}
fn settings(ctx:&egui::Context)->WindowSettings {
    let id=egui::Id::new("floating_media_settings");
    if let Some(value)=ctx.data(|data|data.get_temp(id)){return value;}
    let value=WindowSettings::path().and_then(|path|WindowSettings::load_from(&path)).unwrap_or_else(|error|{
        crate::error_log::error("video/settings/load",&error);
        ctx.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_settings_error"),error));
        WindowSettings::default()
    });
    ctx.data_mut(|data|data.insert_temp(id,value.clone()));
    value
}

// Paint the settings after the final video opacity/rounding pass so it stays opaque.
fn settings_popup(ui:&egui::Ui,id:egui::Id,button:&egui::Response,contents:impl FnOnce(&mut egui::Ui)){
    if !ui.memory(|memory|memory.is_popup_open(id)){return;}
    let response=egui::Area::new(id).kind(egui::UiKind::Popup).order(egui::Order::Tooltip)
        .fixed_pos(button.rect.left_bottom()).default_width(120.0).constrain(true)
        .show(ui.ctx(),|ui|{
            egui::Frame::popup(ui.style()).fill(egui::Visuals::dark().window_fill).show(ui,|ui|{
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT),contents);
            });
        });
    if ui.input(|input|input.key_pressed(egui::Key::Escape)) || (button.clicked_elsewhere()&&response.response.clicked_elsewhere()) {
        ui.memory_mut(|memory|memory.close_popup());
    }
}

fn valid_close_hotkey(binding: Hotkey) -> bool {
    binding.valid() && !(binding.modifiers == 0 && binding.key == 0x7a) // F11 toggles fullscreen.
}
fn capture_active(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(egui::Id::new("floating_media_capture"))).unwrap_or(false)
}
fn set_capture(ctx: &egui::Context, enabled: bool) {
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("floating_media_capture"), enabled);
        data.remove::<String>(egui::Id::new("floating_media_capture_error"));
    });
    ctx.request_repaint_of(egui::ViewportId::ROOT);
}
fn capture_binding(ctx: &egui::Context) -> Option<Hotkey> {
    if !capture_active(ctx) { return None; }
    for event in ctx.input(|input| input.events.clone()) {
        let egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } = event else { continue; };
        ctx.input_mut(|input| { input.consume_key(modifiers, key); });
        if key == egui::Key::Escape { set_capture(ctx,false); return None; }
        let name = key.name();
        let code = if let Some(number) = name.strip_prefix('F').and_then(|value| value.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) { 0x6f + number }
            else if name.len()==1 && name.as_bytes()[0].is_ascii_alphanumeric() { u32::from(name.as_bytes()[0].to_ascii_uppercase()) }
            else { 0 };
        let binding = Hotkey { modifiers: u32::from(modifiers.ctrl||modifiers.command)*2 + u32::from(modifiers.alt) + u32::from(modifiers.shift)*4, key: code };
        if valid_close_hotkey(binding) { set_capture(ctx,false); return Some(binding); }
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("floating_media_capture_error"),crate::localization::tr("请选择 Ctrl／Alt 组合键或功能键；F11 需组合键，F12 不可使用。").to_owned()));
    }
    None
}
/// Keep title and buttons together so dragging cannot promote the title over X.
fn title_bar(ctx: &egui::Context, bounds: egui::Rect, title: &str, visible: bool) -> bool {
    let passthrough=settings(ctx).passthrough_active();
    let size = egui::vec2((bounds.width() - 12.0).max(56.0), 28.0);
    egui::Area::new(egui::Id::new("floating_media_title"))
        .order(egui::Order::Foreground)
        .sense(egui::Sense::hover())
        .fixed_pos(bounds.min + egui::vec2(6.0, 6.0))
        .default_size(size)
        .constrain(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let close_rect =
                egui::Rect::from_min_max(rect.right_top() - egui::vec2(28.0, 0.0), rect.max);
            let menu_rect=egui::Rect::from_min_size(rect.min,egui::vec2(28.0,28.0));
            let drag_rect = egui::Rect::from_min_max(menu_rect.right_top(), close_rect.left_bottom());
            if !passthrough {
                let drag = ui
                .interact(drag_rect, ui.id().with("drag"), egui::Sense::drag())
                .on_hover_text(format!(
                    "{}\n{}",
                    title,
                    crate::localization::tr("拖动移动窗口")
                ));
            if drag.hovered() || drag.dragged() {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }
            if drag.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            }
            if !visible {
                return false;
            }
            if !passthrough {
                ui.painter().rect_filled(rect, 5.0, backdrop(egui::Color32::from_gray(28)));
            }
            let menu=ui.interact(menu_rect,ui.id().with("settings"),egui::Sense::click_and_drag());
            if menu.drag_started(){ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);}
            if menu.hovered()||menu.dragged(){ctx.set_cursor_icon(egui::CursorIcon::Grab);}
            let r=menu_rect.shrink(8.0);
            for y in [r.center().y-4.0,r.center().y,r.center().y+4.0] {
                ui.painter().line_segment([egui::pos2(r.left(),y),egui::pos2(r.right(),y)],egui::Stroke::new(1.5_f32,egui::Color32::WHITE));
            }
            let popup=ui.id().with("settings_popup");
            if menu.clicked(){ui.memory_mut(|memory|memory.toggle_popup(popup));set_capture(ctx,false);}
            ctx.data_mut(|data|{data.remove::<egui::Rect>(egui::Id::new("floating_media_settings_rect"));});
            settings_popup(ui,popup,&menu,|ui|{
                let mut value=settings(ctx);
                let old=value.clone();
                crate::theme::small_toggle_switch(ui,crate::localization::tr("置顶"),&mut value.topmost);
                ui.horizontal(|ui|{
                    ui.label(crate::localization::tr("不透明度"));
                    ui.add(egui::DragValue::new(&mut value.opacity).range(20.0..=100.0).speed(1.0).max_decimals(0).suffix("%"));
                });
                ui.add_enabled_ui(cfg!(windows)&&value.topmost,|ui|{
                    crate::theme::small_toggle_switch(ui,crate::localization::tr("鼠标穿透"),&mut value.passthrough);
                });
                if let Some(error)=ctx.data(|data|data.get_temp::<String>(egui::Id::new("floating_media_settings_error"))){
                    ui.colored_label(egui::Color32::LIGHT_RED,crate::localization::tr("保存失败")).on_hover_text(error);
                }
                if let Some(error)=ctx.data(|data|data.get_temp::<String>(egui::Id::new("floating_media_hotkey_error"))){
                    ui.colored_label(egui::Color32::LIGHT_RED,crate::localization::tr("老板键不可用")).on_hover_text(error);
                }
                if let Some(error)=ctx.data(|data|data.get_temp::<String>(egui::Id::new("floating_media_capture_error"))){ui.colored_label(egui::Color32::LIGHT_RED,error);}
                // Keep the configurable shortcut as the final menu row.
                ui.horizontal(|ui|{
                    ui.label(crate::localization::tr("老板键"));
                    let label=if capture_active(ctx){crate::localization::tr("请按快捷键…").to_owned()}else{value.boss_hotkey.label()};
                    if ui.button(label).on_hover_text(crate::localization::tr("悬浮窗口存在时全局生效；设置时按 Esc 取消。")).clicked(){set_capture(ctx,!capture_active(ctx));}
                });
                if let Some(binding)=capture_binding(ctx){value.boss_hotkey=binding;}
                if old!=value {
                    let error=WindowSettings::path().and_then(|path|value.save_to(&path)).err();
                    if let Some(error)=&error{crate::error_log::error("video/settings/save",error);}
                    ctx.data_mut(|data|{
                        let id=egui::Id::new("floating_media_settings_error");
                        data.remove::<String>(id);
                        if let Some(error)=error{data.insert_temp(id,error);}
                    });
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if value.topmost{egui::WindowLevel::AlwaysOnTop}else{egui::WindowLevel::Normal}));
                    ctx.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_settings"),value));
                    ctx.request_repaint();
                }
                ctx.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_settings_rect"),ui.min_rect().expand(8.0)));
            });
            if !ui.memory(|memory|memory.is_popup_open(popup)) && capture_active(ctx) { set_capture(ctx,false); }
            if !passthrough {
            let galley = egui::WidgetText::from(title).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                (drag_rect.width() - 16.0).max(1.0),
                egui::FontId::proportional(12.0),
            );
            ui.painter().galley(
                drag_rect.center() - galley.size() * 0.5,
                galley,
                egui::Color32::WHITE,
            );
            }
            let close = ui.interact(close_rect, ui.id().with("close"), egui::Sense::click());
            let r = close_rect.shrink(8.0);
            let stroke = egui::Stroke::new(1.5_f32, egui::Color32::WHITE);
            ui.painter()
                .line_segment([r.left_top(), r.right_bottom()], stroke);
            ui.painter()
                .line_segment([r.right_top(), r.left_bottom()], stroke);
            close
                .on_hover_text(crate::localization::tr("关闭悬浮窗口并暂停"))
                .clicked()
        })
        .inner
}

#[derive(Clone)]
struct Placement {
    path: PathBuf,
    size: egui::Vec2,
}

fn initial_size(video: Option<egui::Vec2>, monitor: egui::Vec2) -> egui::Vec2 {
    let video = video
        .filter(|v| v.is_finite() && v.x > 0.0 && v.y > 0.0)
        .unwrap_or(egui::vec2(16.0, 9.0));
    let monitor = if monitor.is_finite() && monitor.x > 0.0 && monitor.y > 0.0 {
        monitor
    } else {
        egui::vec2(1280.0, 800.0)
    };
    let ratio = video.x / video.y;
    let preferred = egui::vec2((160_000.0 * ratio).sqrt(), (160_000.0 / ratio).sqrt());
    let maximum = ((monitor - egui::vec2(80.0, 100.0)) * egui::vec2(0.6, 0.85))
        .min(egui::vec2(640.0, 600.0))
        .max(egui::Vec2::splat(1.0));
    let scale = (maximum.x / preferred.x)
        .min(maximum.y / preferred.y)
        .min(1.0);
    (preferred * scale + egui::Vec2::splat(24.0)).round()
}

pub(crate) fn show(
    ctx: &egui::Context,
    path: &Path,
    title: &str,
    video_size: Option<egui::Vec2>,
    mut render: impl FnMut(&mut egui::Ui),
) {
    if ctx.data(|data|data.get_temp::<BossState>(boss_id())).is_some_and(|state|state.path!=path){ctx.data_mut(|data|{data.remove::<BossState>(boss_id());data.remove::<Geometry>(egui::Id::new("floating_media_geometry"));});}
    if hotkey::poll(ctx,settings(ctx).boss_hotkey,capture_active(ctx)) {
        toggle_boss(ctx);
    }
    let placement_id = egui::Id::new("floating_media_placement");
    let previous = ctx.data(|data| data.get_temp::<Placement>(placement_id));
    let fresh = previous
        .as_ref()
        .is_none_or(|placement| placement.path != path);
    let placement = if fresh {
        let monitor = ctx
            .input(|input| input.viewport().monitor_size)
            .unwrap_or(egui::vec2(1280.0, 800.0));
        let placement = Placement {
            path: path.to_owned(),
            size: initial_size(video_size, monitor),
        };
        ctx.data_mut(|data| data.insert_temp(placement_id, placement.clone()));
        placement
    } else {
        previous.unwrap()
    };
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(true)
        .with_window_level(if settings(ctx).topmost {egui::WindowLevel::AlwaysOnTop}else{egui::WindowLevel::Normal})
        .with_inner_size(placement.size)
        .with_min_inner_size(placement.size.min(egui::vec2(300.0, 200.0)));
    ctx.show_viewport_immediate(viewport(), builder, |child, class| {
        #[cfg(not(windows))]
        if hotkey::poll(child,settings(child).boss_hotkey,capture_active(child)) {toggle_boss(child);}
        if class == egui::ViewportClass::Embedded {
            // The desktop backend supports native viewports. Retain an escape route on other backends.
            egui::Window::new(crate::localization::tr("独立窗口播放")).show(child, |ui| {
                return_button(ui);
                render(ui);
            });
            return;
        }
        if fresh {
            child.send_viewport_cmd(egui::ViewportCommand::InnerSize(placement.size));
            child.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
            child.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_native_passthrough"),false));
        }
        if child.input(|input| input.viewport().close_requested()) {
            close_and_pause(child);
            child.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            return;
        }
        if !capture_active(child) && child.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
            set_fullscreen(child, !is_fullscreen(child));
        }
        if !capture_active(child) && child.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            if is_fullscreen(child) {
                set_fullscreen(child, false);
            } else {
                return_to_tab(child);
                return;
            }
        }
        if boss_hidden(child){return;}
        if !is_fullscreen(child){
            if let Some(geometry)=child.input(|input|{let info=input.viewport();if info.minimized==Some(true){return None;}Some(Geometry{position:info.outer_rect?.min,size:info.inner_rect?.size()})}){
                child.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_geometry"),geometry));
            }
        }
        let frame = if is_fullscreen(child) {
            egui::Frame::NONE.fill(egui::Color32::BLACK)
        } else {
            egui::Frame::NONE
                .fill(egui::Color32::TRANSPARENT)
                .outer_margin(12.0)
                .inner_margin(0.0)
                .corner_radius(12.0)
        };
        egui::CentralPanel::default()
            .frame(frame)
            .show(child, |ui| {
                ui.visuals_mut().clone_from(&egui::Visuals::dark());
                if !is_fullscreen(child) {
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, egui::Color32::BLACK);
                }
                set_source(child, path);
                render(ui);
            });
        let bounds = if is_fullscreen(child) {
            child.screen_rect()
        } else {
            child.screen_rect().shrink(12.0)
        };
        if !is_fullscreen(child)
            && title_bar(child, bounds, title, settings(child).passthrough_active() || fullscreen_controls_visible(child))
        {
            close_and_pause(child);
        }
        update_mouse_passthrough(child,bounds,title);
        if !is_fullscreen(child) {
            // Keep resize hit regions above transport controls, including both bottom corners.
            resize_edges(child, bounds);
            let layer=egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("floating_media_rounding"),
            );
            child.move_to_top(layer);
            let painter = child.layer_painter(layer);
            painter.add(crate::render_system::video::rounded_clip_callback(
                bounds, 12.0, settings(child).opacity / 100.0,
            ));
        }
    });
    // Consume the transition once, after the native player has been created.
    // A later manual restore of the root must never trigger another minimization.
    let minimize = ctx
        .data_mut(|data| data.remove_temp::<bool>(egui::Id::new("media_minimize_after_detach")))
        .unwrap_or(false);
    if minimize && owner(ctx).is_some() {
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            egui::ViewportCommand::Minimized(true),
        );
    }
}

fn passthrough_at(cursor:Option<egui::Pos2>,button:egui::Rect,close:egui::Rect,popup:Option<egui::Rect>)->bool {
    cursor.is_some_and(|point|!button.contains(point)&&!close.contains(point)&&!popup.is_some_and(|rect|rect.contains(point)))
}

fn update_mouse_passthrough(ctx:&egui::Context,bounds:egui::Rect,title:&str){
    let enabled=settings(ctx).passthrough_active()&&!is_fullscreen(ctx);
    let button=egui::Rect::from_min_size(bounds.min+egui::vec2(6.0,6.0),egui::vec2(28.0,28.0));
    let close=egui::Rect::from_min_size(bounds.right_top()+egui::vec2(-34.0,6.0),egui::vec2(28.0,28.0));
    let popup=ctx.data(|data|data.get_temp::<egui::Rect>(egui::Id::new("floating_media_settings_rect")));
    let pass=enabled&&passthrough_at(native_cursor(ctx),button,close,popup);
    let id=egui::Id::new("floating_media_native_passthrough");
    let previous=ctx.data(|data|data.get_temp::<bool>(id)).unwrap_or(false);
    if previous!=pass {
        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(pass));
        ctx.data_mut(|data|data.insert_temp(id,pass));
    }
    if enabled {
        // Native cursor polling still works while winit no longer receives pointer events.
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    maintain_layered_alpha(title);
}

#[cfg(windows)]
fn native_cursor(ctx:&egui::Context)->Option<egui::Pos2>{
    #[repr(C)] struct Point{x:i32,y:i32}
    #[link(name="user32")] unsafe extern "system" {fn GetCursorPos(point:*mut Point)->i32;}
    let mut point=Point{x:0,y:0};
    if unsafe{GetCursorPos(&mut point)}==0{return None;}
    let origin=ctx.input(|input|input.viewport().inner_rect)?.min;
    Some((egui::vec2(point.x as f32,point.y as f32)/ctx.pixels_per_point()-origin.to_vec2()).to_pos2())
}
#[cfg(not(windows))]
fn native_cursor(ctx:&egui::Context)->Option<egui::Pos2>{ctx.input(|input|input.pointer.hover_pos())}

// Windows requires layered alpha initialization when winit enables passthrough.
#[cfg(windows)]
fn maintain_layered_alpha(title:&str){
    use std::ffi::c_void;
    #[link(name="user32")] unsafe extern "system" {
        fn FindWindowW(class:*const u16,title:*const u16)->*mut c_void;
        fn GetWindowThreadProcessId(window:*mut c_void,pid:*mut u32)->u32;
        fn GetWindowLongPtrW(window:*mut c_void,index:i32)->isize;
        fn GetLayeredWindowAttributes(window:*mut c_void,key:*mut u32,alpha:*mut u8,flags:*mut u32)->i32;
        fn SetLayeredWindowAttributes(window:*mut c_void,key:u32,alpha:u8,flags:u32)->i32;
    }
    let title:Vec<u16>=title.encode_utf16().chain(Some(0)).collect();
    unsafe{
        let window=FindWindowW(std::ptr::null(),title.as_ptr());
        if window.is_null(){return;}
        let mut pid=0;GetWindowThreadProcessId(window,&mut pid);
        if pid!=std::process::id()||GetWindowLongPtrW(window,-20)&0x80000==0{return;}
        let(mut key,mut alpha,mut flags)=(0,0,0);
        if GetLayeredWindowAttributes(window,&mut key,&mut alpha,&mut flags)==0||alpha!=255||flags!=2{
            SetLayeredWindowAttributes(window,0,255,2);
        }
    }
}
#[cfg(not(windows))]
fn maintain_layered_alpha(_title:&str){}

fn resize_edges(ctx: &egui::Context, r: egui::Rect) {
    use egui::ResizeDirection::*;
    let e = 6.0;
    let c = 12.0;
    let regions = [
        (
            NorthWest,
            egui::Rect::from_min_size(r.min, egui::vec2(c, c)),
            egui::CursorIcon::ResizeNwSe,
        ),
        (
            NorthEast,
            egui::Rect::from_min_size(r.right_top() - egui::vec2(c, 0.0), egui::vec2(c, c)),
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            SouthWest,
            egui::Rect::from_min_size(r.left_bottom() - egui::vec2(0.0, c), egui::vec2(c, c)),
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            SouthEast,
            egui::Rect::from_min_size(r.max - egui::vec2(c, c), egui::vec2(c, c)),
            egui::CursorIcon::ResizeNwSe,
        ),
        (
            North,
            egui::Rect::from_min_max(
                r.min + egui::vec2(c, 0.0),
                r.right_top() + egui::vec2(-c, e),
            ),
            egui::CursorIcon::ResizeVertical,
        ),
        (
            South,
            egui::Rect::from_min_max(
                r.left_bottom() + egui::vec2(c, -e),
                r.max - egui::vec2(c, 0.0),
            ),
            egui::CursorIcon::ResizeVertical,
        ),
        (
            West,
            egui::Rect::from_min_max(
                r.min + egui::vec2(0.0, c),
                r.left_bottom() + egui::vec2(e, -c),
            ),
            egui::CursorIcon::ResizeHorizontal,
        ),
        (
            East,
            egui::Rect::from_min_max(
                r.right_top() + egui::vec2(-e, c),
                r.max - egui::vec2(0.0, c),
            ),
            egui::CursorIcon::ResizeHorizontal,
        ),
    ];
    for (index, (direction, rect, cursor)) in regions.into_iter().enumerate() {
        egui::Area::new(egui::Id::new(("floating_media_resize", index)))
            .order(egui::Order::Tooltip)
            .fixed_pos(rect.min)
            .default_size(rect.size())
            .constrain(false)
            .show(ctx, |ui| {
                let response = ui
                    .allocate_response(rect.size(), egui::Sense::drag())
                    .on_hover_cursor(cursor);
                if response.is_pointer_button_down_on()
                    && ui.input(|input| input.pointer.button_pressed(egui::PointerButton::Primary))
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthrough_requires_topmost_without_erasing_saved_preference(){
        let mut settings=WindowSettings{topmost:false,passthrough:true,..Default::default()};
        assert!(!settings.passthrough_active());
        settings.topmost=true;
        assert!(settings.passthrough_active());
        settings.topmost=false;
        assert!(!settings.passthrough_active());
        assert!(settings.passthrough);
        settings.topmost=true;settings.passthrough=false;
        assert!(!settings.passthrough_active());
    }

    #[test]
    fn floating_settings_restore_saved_values_and_accept_missing_fields() {
        let directory=std::env::temp_dir().join(format!("uyav-floating-settings-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let path=directory.join("floating_video.json");
        assert_eq!(WindowSettings::load_from(&path).unwrap(),WindowSettings::default());
        let saved=WindowSettings{topmost:true,opacity:75.0,passthrough:true,..Default::default()};
        saved.save_to(&path).unwrap();
        assert_eq!(WindowSettings::load_from(&path).unwrap(),saved);
        let changed=WindowSettings{topmost:false,opacity:42.0,passthrough:false,boss_hotkey:Hotkey{modifiers:3,key:0x58}};
        changed.save_to(&path).unwrap();
        assert_eq!(WindowSettings::load_from(&path).unwrap(),changed,"Second save replaces the existing preferences");
        std::fs::write(&path,br#"{"opacity":300}"#).unwrap();
        assert_eq!(WindowSettings::load_from(&path).unwrap(),WindowSettings::default());
        std::fs::write(&path,br#"{"opacity":1,"topmost":true}"#).unwrap();
        assert_eq!(WindowSettings::load_from(&path).unwrap(),WindowSettings{opacity:20.0,topmost:true,passthrough:false,..Default::default()});
        std::fs::write(&path,b"broken json").unwrap();
        assert!(WindowSettings::load_from(&path).is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn passthrough_title_keeps_menu_and_close_and_distinguishes_click_from_drag() {
        let ctx=egui::Context::default();
        ctx.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_settings"),WindowSettings{topmost:true,passthrough:true,..Default::default()}));
        let bounds=egui::Rect::from_min_size(egui::pos2(12.0,12.0),egui::vec2(616.0,336.0));
        let frame=|events|ctx.run(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(640.0,360.0))),events,..Default::default()},|ctx|{assert!(!title_bar(ctx,bounds,"Sample video.mp4",true));});
        frame(vec![]);
        let output=frame(vec![]);
        assert_eq!(output.shapes.iter().filter(|shape|matches!(shape.shape,egui::Shape::LineSegment{..})).count(),5);
        assert!(!output.shapes.iter().any(|shape|matches!(shape.shape,egui::Shape::Text(_))));
        assert!(!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Rect(rect) if rect.fill!=egui::Color32::TRANSPARENT)));
        let button=|pos,pressed|egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE};
        let start=egui::pos2(32.0,32.0);
        frame(vec![egui::Event::PointerMoved(start)]);
        frame(vec![button(start,true)]);
        frame(vec![button(start,false)]);
        assert!(ctx.memory(|memory|memory.any_popup_open()),"Click opens settings");
        ctx.memory_mut(|memory|memory.close_popup());
        frame(vec![]);
        frame(vec![button(start,true)]);
        let end=start+egui::vec2(40.0,0.0);
        let moved=frame(vec![egui::Event::PointerMoved(end)]);
        assert!(moved.viewport_output.values().any(|viewport|viewport.commands.iter().any(|command|matches!(command,egui::ViewportCommand::StartDrag))),"Dragging the menu initiates native movement");
        frame(vec![button(end,false)]);
        assert!(!ctx.memory(|memory|memory.any_popup_open()),"Drag must not open settings");
    }

    #[test]
    fn passthrough_preserves_settings_close_and_open_menu() {
        let button=egui::Rect::from_min_size(egui::pos2(18.0,18.0),egui::vec2(28.0,28.0));
        let close=egui::Rect::from_min_size(egui::pos2(594.0,18.0),egui::vec2(28.0,28.0));
        let popup=egui::Rect::from_min_size(egui::pos2(18.0,46.0),egui::vec2(130.0,90.0));
        assert!(!WindowSettings::default().passthrough);
        assert!(!passthrough_at(Some(close.center()),button,close,None));
        assert!(!passthrough_at(Some(button.center()),button,close,None));
        assert!(!passthrough_at(Some(popup.center()),button,close,Some(popup)));
        assert!(passthrough_at(Some(popup.center()),button,close,None));
        for point in [egui::pos2(500.0,25.0),egui::pos2(300.0,300.0),egui::pos2(20.0,400.0)] {
            assert!(passthrough_at(Some(point),button,close,Some(popup)));
        }
        // A failed native cursor query must restore input instead of trapping the user.
        assert!(!passthrough_at(None,button,close,Some(popup)));
    }

    #[test]
    fn passthrough_close_button_is_clickable_without_showing_the_title() {
        let ctx=egui::Context::default();
        ctx.data_mut(|data|data.insert_temp(egui::Id::new("floating_media_settings"),WindowSettings{topmost:true,passthrough:true,..Default::default()}));
        let bounds=egui::Rect::from_min_size(egui::pos2(12.0,12.0),egui::vec2(616.0,336.0));
        let frame=|events|{
            let mut closed=false;
            let output=ctx.run(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(640.0,360.0))),events,..Default::default()},|ctx|{closed=title_bar(ctx,bounds,"Sample video.mp4",true);});
            (closed,output)
        };
        frame(vec![]); frame(vec![]);
        let pos=bounds.right_top()+egui::vec2(-20.0,20.0);
        let button=|pressed|egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE};
        frame(vec![egui::Event::PointerMoved(pos)]); frame(vec![button(true)]);
        let (closed,output)=frame(vec![button(false)]);
        assert!(closed,"The visible X must remain interactive during passthrough");
        assert!(!output.viewport_output.values().any(|v|v.commands.iter().any(|c|matches!(c,egui::ViewportCommand::StartDrag))));
    }

    #[test]
    fn boss_shortcut_capture_validates_keys_and_escape_only_cancels_capture() {
        let ctx=egui::Context::default();
        assert_eq!(WindowSettings::default().boss_hotkey.label(),"Ctrl+Q");
        let frame=|key,modifiers|{
            let mut binding=None;
            let _ = ctx.run(egui::RawInput{modifiers,events:vec![egui::Event::Key{key,physical_key:None,pressed:true,repeat:false,modifiers}],..Default::default()},|ctx|{binding=capture_binding(ctx);}); binding
        };
        set_capture(&ctx,true);
        assert!(frame(egui::Key::Q,egui::Modifiers::NONE).is_none()); assert!(capture_active(&ctx));
        assert!(frame(egui::Key::F11,egui::Modifiers::NONE).is_none()); assert!(capture_active(&ctx));
        let binding=frame(egui::Key::X,egui::Modifiers::CTRL|egui::Modifiers::SHIFT).unwrap();
        assert_eq!(binding.label(),"Ctrl+Shift+X"); assert!(!capture_active(&ctx));
        set_capture(&ctx,true); assert!(frame(egui::Key::Escape,egui::Modifiers::NONE).is_none()); assert!(!capture_active(&ctx));
        assert!(!valid_close_hotkey(Hotkey{modifiers:2,key:0x7b}));
    }
    #[test]
    fn boss_toggle_retains_owner_and_geometry_and_does_not_close(){
        let ctx=egui::Context::default();let path=PathBuf::from("movie.mp4");
        ctx.data_mut(|data|{data.insert_temp(owner_id(),path.clone());data.insert_temp(egui::Id::new("floating_media_geometry"),Geometry{position:egui::pos2(100.0,200.0),size:egui::vec2(640.0,360.0)});});
        let _=ctx.run(egui::RawInput::default(),|ctx|toggle_boss(ctx));
        assert!(boss_hidden(&ctx));assert_eq!(owner(&ctx),Some(path.clone()));assert_eq!(take_boss_action(&ctx),Some((path.clone(),true,false)));assert!(take_pause(&ctx).is_none());
        boss_resume_state(&ctx,true);
        let _=ctx.run(egui::RawInput::default(),|ctx|toggle_boss(ctx));
        assert!(!boss_hidden(&ctx));assert_eq!(owner(&ctx),Some(path.clone()));assert_eq!(take_boss_action(&ctx),Some((path,false,true)));
        let geometry=ctx.data(|data|data.get_temp::<Geometry>(egui::Id::new("floating_media_geometry"))).unwrap();assert_eq!(geometry.position,egui::pos2(100.0,200.0));assert_eq!(geometry.size,egui::vec2(640.0,360.0));
    }
    #[test]
    fn old_close_binding_migrates_to_boss_binding(){
        let settings:WindowSettings=serde_json::from_str(r#"{"close_hotkey":{"modifiers":3,"key":88}}"#).unwrap();
        assert_eq!(settings.boss_hotkey,Hotkey{modifiers:3,key:88});
        let json=serde_json::to_value(settings).unwrap();assert!(json.get("boss_hotkey").is_some());assert!(json.get("close_hotkey").is_none());
    }

    #[test]
    fn initial_window_uses_native_aspect_instead_of_native_resolution() {
        let monitor = egui::vec2(1920.0, 1080.0);
        let landscape = initial_size(Some(egui::vec2(1920.0, 1080.0)), monitor);
        let portrait = initial_size(Some(egui::vec2(1080.0, 1920.0)), monitor);
        for (size, ratio) in [(landscape, 16.0 / 9.0), (portrait, 9.0 / 16.0)] {
            let body = size - egui::Vec2::splat(24.0);
            assert!((body.x / body.y - ratio).abs() < 0.01);
            assert!(size.x >= 250.0 && size.y >= 250.0 && size.x <= 664.0 && size.y <= 624.0);
        }
        assert_eq!(
            landscape,
            initial_size(Some(egui::vec2(80.0, 45.0)), monitor)
        );
        let small = initial_size(Some(egui::vec2(1080.0, 1920.0)), egui::vec2(800.0, 600.0));
        assert!(small.x < 800.0 && small.y < 600.0);
    }

    #[test]
    fn close_stays_clickable_after_title_drag_without_starting_another_drag() {
        let ctx = egui::Context::default();
        let bounds = egui::Rect::from_min_size(egui::pos2(12.0, 12.0), egui::vec2(616.0, 336.0));
        let frame = |events: Vec<egui::Event>| {
            let mut closed = false;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(640.0, 360.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    closed |= title_bar(ctx, bounds, "Sample video.mp4", true);
                },
            );
            let drag = output.viewport_output.values().any(|viewport| {
                viewport
                    .commands
                    .iter()
                    .any(|command| matches!(command, egui::ViewportCommand::StartDrag))
            });
            (closed, drag)
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![]);
        frame(vec![]);
        let start = egui::pos2(80.0, 32.0);
        let end = egui::pos2(140.0, 32.0);
        let first = frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        let moved = frame(vec![egui::Event::PointerMoved(end)]);
        let released = frame(vec![button(end, false)]);
        assert!(
            first.1 || moved.1 || released.1,
            "Title must initiate native window dragging"
        );
        assert!(
            !first.0 && !moved.0 && !released.0,
            "Dragging title must not close"
        );
        let close = bounds.right_top() + egui::vec2(-20.0, 20.0);
        frame(vec![egui::Event::PointerMoved(close)]);
        let pressed = frame(vec![button(close, true)]);
        let released = frame(vec![button(close, false)]);
        assert!(
            !pressed.1 && !released.1,
            "Close must not initiate a title drag"
        );
        assert!(
            released.0,
            "Close must remain clickable after promoting the title layer"
        );
    }
}
