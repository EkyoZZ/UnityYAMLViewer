//! Independent native playback windows, each sharing its own tab player.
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
// Immediate viewport callbacks run synchronously on the rendering thread.
// Scope all egui state/area IDs to the window without re-entering ctx.data locks.
thread_local! {static CURRENT_VIEW:std::cell::Cell<Option<egui::ViewportId>>=const{std::cell::Cell::new(None)};}
struct ViewScope(Option<egui::ViewportId>);
impl ViewScope {fn new(id:egui::ViewportId)->Self{Self(CURRENT_VIEW.with(|value|value.replace(Some(id))))}}
impl Drop for ViewScope{fn drop(&mut self){CURRENT_VIEW.with(|value|value.set(self.0));}}
pub(crate) fn viewport_for(path:&Path)->egui::ViewportId{egui::ViewportId::from_hash_of(("floating_media_player",path))}
pub(crate) fn viewport()->egui::ViewportId{CURRENT_VIEW.with(|value|value.get()).unwrap_or_else(||egui::ViewportId::from_hash_of("floating_media_player"))}
fn scoped(name:&str)->egui::Id{egui::Id::new((name,viewport()))}
fn windows_id()->egui::Id{egui::Id::new("floating_media_windows")}
pub(crate) fn owners(ctx:&egui::Context)->Vec<PathBuf>{ctx.data(|data|data.get_temp::<Vec<PathBuf>>(windows_id())).unwrap_or_default()}
pub(crate) fn contains(ctx:&egui::Context,path:&Path)->bool{owners(ctx).iter().any(|owner|owner==path)}
fn attach(ctx:&egui::Context,path:PathBuf){
    ctx.data_mut(|data|{let mut windows=data.get_temp::<Vec<PathBuf>>(windows_id()).unwrap_or_default();if !windows.contains(&path){windows.push(path.clone());}data.insert_temp(windows_id(),windows);data.insert_temp(owner_id(),path.clone());});
    if ctx.data(|data|data.get_temp::<bool>(egui::Id::new("floating_media_shared_boss_hidden"))).unwrap_or(false){apply_boss(ctx,&path,true);}
}
pub(crate) fn is_window(ctx:&egui::Context)->bool{ctx.viewport_id()==viewport()}
pub(crate) fn controls_locked(ctx:&egui::Context)->bool{is_window(ctx)&&!is_fullscreen(ctx)&&settings(ctx).passthrough_active()}
pub(crate) fn fullscreen_window(ctx:&egui::Context,path:&Path){
    ctx.data_mut(|data|data.insert_temp(owner_id(),path.to_owned()));
    let id=viewport_for(path);set_fullscreen_for(ctx,id,true);
    ctx.send_viewport_cmd_to(id,egui::ViewportCommand::Minimized(false));ctx.send_viewport_cmd_to(id,egui::ViewportCommand::Focus);
}
pub(crate) fn owner(ctx:&egui::Context)->Option<PathBuf>{
    if let Some(current)=CURRENT_VIEW.with(|value|value.get()) {
        owners(ctx).into_iter().find(|path|viewport_for(path)==current)
    } else {ctx.data(|data|data.get_temp(owner_id()))}
}
pub(crate) fn restore_geometry(ctx:&egui::Context,id:egui::ViewportId){
    let geometry=ctx.data(|data|data.get_temp::<Geometry>(egui::Id::new(("floating_media_geometry",id))));
    if let Some(geometry)=geometry{
        ctx.send_viewport_cmd_to(id,egui::ViewportCommand::OuterPosition(geometry.position));
        ctx.send_viewport_cmd_to(id,egui::ViewportCommand::InnerSize(geometry.size));
    }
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
    ctx.data_mut(|data|{let id=egui::Id::new("media_floating_pause");let mut paths=data.remove_temp::<Vec<PathBuf>>(id).unwrap_or_default();let path=paths.pop();if !paths.is_empty(){data.insert_temp(id,paths);}path})
}
#[derive(Clone,Default)]
struct BossState{path:PathBuf,hidden:bool,resume:bool,fullscreen:bool}
#[derive(Clone)]
struct Geometry{position:egui::Pos2,size:egui::Vec2}
fn boss_id()->egui::Id{scoped("floating_media_boss_state")}
pub(crate) fn take_boss_action(ctx:&egui::Context)->Option<(PathBuf,bool,bool)>{
    ctx.data_mut(|data|{let id=egui::Id::new("floating_media_boss_action");let mut events=data.remove_temp::<Vec<(PathBuf,bool,bool)>>(id).unwrap_or_default();let event=events.pop();if !events.is_empty(){data.insert_temp(id,events);}event})
}
pub(crate) fn boss_resume_state(ctx:&egui::Context,path:&Path,resume:bool){let _scope=ViewScope::new(viewport_for(path));if let Some(mut state)=ctx.data(|data|data.get_temp::<BossState>(boss_id())){state.resume=resume;ctx.data_mut(|data|data.insert_temp(boss_id(),state));}}
fn boss_hidden(ctx:&egui::Context)->bool{ctx.data(|data|data.get_temp::<BossState>(boss_id())).is_some_and(|state|state.hidden)}
fn apply_boss(ctx:&egui::Context,path:&Path,hidden:bool){
    let _scope=ViewScope::new(viewport_for(path));
    let mut state=ctx.data(|data|data.get_temp::<BossState>(boss_id())).unwrap_or_else(||BossState{path:path.to_owned(),..Default::default()});
    if state.hidden==hidden{return;}
    state.hidden=hidden;
    if hidden {
        state.fullscreen=ctx.data(|data|data.get_temp::<bool>(egui::Id::new(("media_fullscreen",viewport())))).unwrap_or(false);
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::MousePassthrough(false));
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_native_passthrough"),false));
        set_fullscreen_for(ctx,viewport(),false);
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Minimized(true));
    } else {
        ctx.send_viewport_cmd_to(viewport(),egui::ViewportCommand::Minimized(false));
        restore_geometry(ctx,viewport());
        set_fullscreen_for(ctx,viewport(),state.fullscreen);
    }
    ctx.data_mut(|data|{
        let id=egui::Id::new("floating_media_boss_action");
        let mut events=data.get_temp::<Vec<(PathBuf,bool,bool)>>(id).unwrap_or_default();events.push((path.to_owned(),hidden,state.resume));data.insert_temp(id,events);data.insert_temp(boss_id(),state);
    });
    ctx.request_repaint_of(viewport());
}
fn toggle_boss(ctx:&egui::Context){
    let id=egui::Id::new("floating_media_shared_boss_hidden");
    let hidden=!ctx.data(|data|data.get_temp::<bool>(id)).unwrap_or(false);
    ctx.data_mut(|data|data.insert_temp(id,hidden));
    for path in owners(ctx){apply_boss(ctx,&path,hidden);}
    if !hidden {if let Some(path)=ctx.data(|data|data.get_temp::<PathBuf>(owner_id())){ctx.send_viewport_cmd_to(viewport_for(&path),egui::ViewportCommand::Focus);}}
}

fn close_and_pause(ctx: &egui::Context) {
    if let Some(path) = owner(ctx) {
        ctx.data_mut(|data|{let id=egui::Id::new("media_floating_pause");let mut paths=data.get_temp::<Vec<PathBuf>>(id).unwrap_or_default();paths.push(path);data.insert_temp(id,paths);});
    }
    if is_window(ctx) {
        set_fullscreen(ctx, false);
    }
    dismiss(ctx);
    // In particular, never restore or focus the root viewport on this path.
}
pub(crate) fn dismiss_path(ctx:&egui::Context,path:&Path){if !contains(ctx,path){return;}let _scope=ViewScope::new(viewport_for(path));dismiss(ctx);}
pub(crate) fn dismiss(ctx: &egui::Context) {
    let path=owner(ctx);
    set_fullscreen_for(ctx,viewport(),false);
    ctx.data_mut(|data| {
        let mut windows=data.get_temp::<Vec<PathBuf>>(windows_id()).unwrap_or_default();
        windows.retain(|value|Some(value)!=path.as_ref());
        if data.get_temp::<PathBuf>(owner_id())==path {
            if let Some(next)=windows.last(){data.insert_temp(owner_id(),next.clone());}else{data.remove::<PathBuf>(owner_id());}
        }
        data.insert_temp(windows_id(),windows);
        data.remove::<bool>(egui::Id::new("media_minimize_after_detach"));
        data.remove::<Placement>(scoped("floating_media_placement"));
        data.remove::<bool>(scoped("floating_media_capture"));data.remove::<String>(scoped("floating_media_capture_error"));data.remove::<egui::Rect>(scoped("floating_media_settings_rect"));
        data.remove::<bool>(egui::Id::new(("media_fullscreen", viewport())));
        data.remove::<BossState>(boss_id());let events_id=egui::Id::new("floating_media_boss_action");if let Some(mut events)=data.get_temp::<Vec<(PathBuf,bool,bool)>>(events_id){events.retain(|event|Some(&event.0)!=path.as_ref());data.insert_temp(events_id,events);}
    });
    if owners(ctx).is_empty(){ctx.data_mut(|data|{data.remove::<bool>(egui::Id::new("floating_media_shared_boss_hidden"));});hotkey::stop(ctx);}
    ctx.request_repaint();
}
fn return_to_tab(ctx:&egui::Context){
    if let Some(path)=owner(ctx){ctx.data_mut(|data|data.insert_temp(egui::Id::new("media_return_tab"),path));}
    dismiss(ctx);
    ctx.send_viewport_cmd_to(egui::ViewportId::ROOT,egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(egui::ViewportId::ROOT,egui::ViewportCommand::Focus);
    ctx.request_repaint_of(egui::ViewportId::ROOT);
}

/// Reserve rendering for the native window, avoiding a second decode/UI pass in the tab.
pub(crate) fn tab_placeholder(ui: &mut egui::Ui, path: &Path) -> bool {
    set_source(ui.ctx(), path);
    if ui.ctx().viewport_id() != egui::ViewportId::ROOT || !contains(ui.ctx(),path)
    {
        return false;
    }
    let _scope=ViewScope::new(viewport_for(path));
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
            attach(ui.ctx(),path);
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
        button(ui);
        return_button(ui);
    } else if is_window(ui.ctx()) {
        if fullscreen_button(ui, false) {
            set_fullscreen(ui.ctx(), true);
        }
        return_button(ui);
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
struct WindowSettings { topmost: bool, opacity: f32, audio_text: Option<[u8;3]>, passthrough: bool, #[serde(alias="close_hotkey")] boss_hotkey: Hotkey }
impl Default for WindowSettings {
    fn default() -> Self { Self { topmost: false, opacity: 100.0, audio_text: None, passthrough: false, boss_hotkey: Hotkey { modifiers: 2, key: 0x51 } } }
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
    let id=scoped("floating_media_settings");
    if let Some(mut value)=ctx.data(|data|data.get_temp::<WindowSettings>(id)){if let Some(binding)=ctx.data(|data|data.get_temp::<Hotkey>(egui::Id::new("floating_media_shared_boss_binding"))){value.boss_hotkey=binding;}return value;}
    let value=WindowSettings::path().and_then(|path|WindowSettings::load_from(&path)).unwrap_or_else(|error|{
        crate::error_log::error("video/settings/load",&error);
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings_error"),error));
        WindowSettings::default()
    });
    let mut value=value;
    ctx.data_mut(|data|{let binding=egui::Id::new("floating_media_shared_boss_binding");if let Some(shared)=data.get_temp::<Hotkey>(binding){value.boss_hotkey=shared;}else{data.insert_temp(binding,value.boss_hotkey);}data.insert_temp(id,value.clone());});
    value
}
pub(super) fn glass_active(ctx:&egui::Context)->bool {
    !is_fullscreen(ctx)&&ctx.data(|data|data.get_temp::<bool>(scoped("floating_media_glass_active"))).unwrap_or(false)
}

pub(super) fn set_audio_loading(ctx:&egui::Context, loading:bool) {
    ctx.data_mut(|data|data.insert_temp(scoped("floating_audio_loading"),loading));
}

// Paint only, so the underlying menu and transport retain their hit regions.
pub(super) fn loading_ring(ui:&egui::Ui, rect:egui::Rect) {
    let diameter=rect.width().min(rect.height());
    let width=(diameter*0.055).clamp(2.,3.);
    let radius=(diameter-width)*0.5;
    let turn=std::f32::consts::TAU;
    let angle=ui.input(|input|input.time.fract() as f32)*turn;
    let points=(0..=48).map(|i| {
        rect.center()+egui::Vec2::angled(angle+turn*0.72*i as f32/48.)*radius
    }).collect();
    ui.painter().add(egui::Shape::line(points,egui::Stroke::new(width,ui.visuals().hyperlink_color)));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
}

pub(super) fn audio_text_color(ctx: &egui::Context) -> Option<egui::Color32> {
    settings(ctx).audio_text.map(|[r,g,b]| egui::Color32::from_rgb(r,g,b))
}

fn audio_color_ui(ui: &mut egui::Ui, choice: &mut Option<[u8;3]>) {
    let [r,g,b,_] = ui.visuals().text_color().to_array();
    let id = scoped("floating_lyric_palette");
    let (mut open, mut hue) = ui.data(|d| d.get_temp::<(bool,f32)>(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        let [red,green,blue] = choice.unwrap_or([r,g,b]);
        ui.label(crate::localization::tr("歌词颜色"));
        let preview = ui.add(egui::Button::new("")
            .fill(egui::Color32::from_rgb(red,green,blue))
            .stroke(egui::Stroke::new(1.,egui::Color32::GRAY))
            .min_size(egui::vec2(34.,19.)));
        if preview.clicked() { open = !open; }
        for shade in [0,255] {
            if ui.add(egui::Button::new("").min_size(egui::vec2(21.,19.))
                .fill(egui::Color32::from_gray(shade))
                .stroke(egui::Stroke::new(1.,egui::Color32::GRAY))).clicked() {
                *choice = Some([shade;3]);
            }
        }
        if ui.small_button(crate::localization::tr("默认")).clicked() {
            *choice = None;
        }
    });
    if open {
        let rgb = choice.unwrap_or([r,g,b]);
        let [red,green,blue] = rgb.map(|c| f64::from(c)/255.);
        let mut rgba = [red,green,blue,1.];
        let side = (ui.ctx().content_rect().height()-200.).clamp(100.,220.);
        crate::color_property::palette(ui,&mut rgba,&mut hue,side);
        let [red,green,blue,_] = rgba.map(|c| (c*255.).round() as u8);
        if [red,green,blue] != rgb {
            *choice = Some([red,green,blue]);
        }
    }
    ui.data_mut(|d| d.insert_temp(id,(open,hue)));
}

// Keep settings above the media and overlays. On Windows, native opacity affects the whole window.
fn settings_popup(ui:&egui::Ui,id:egui::Id,button:&egui::Response,audio:bool,contents:impl FnOnce(&mut egui::Ui)){
    if !egui::Popup::is_id_open(ui.ctx(), id){return;}
    // This custom tooltip layer owns popup painting, so renew its memory state.
    egui::Popup::open_id(ui.ctx(), id);
    let popup_style=ui.style().clone();
    let response=egui::Area::new(id).kind(egui::UiKind::Popup).order(egui::Order::Tooltip)
        .fixed_pos(button.rect.left_bottom()).default_width(if audio {240.} else {120.}).constrain(true)
        .show(ui.ctx(),|ui|{
            ui.set_style(popup_style);
            egui::Frame::popup(ui.style()).show(ui,|ui|{
                let height=(ui.ctx().content_rect().height()-58.).max(60.);
                if audio && height < 280. {
                    egui::ScrollArea::vertical().max_height(height).show(ui,|ui|{
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT),contents);
                    });
                } else {
                    ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT),contents);
                }
            });
        });
    if ui.input(|input|input.key_pressed(egui::Key::Escape)) || (button.clicked_elsewhere()&&response.response.clicked_elsewhere()) {
        egui::Popup::close_all(ui.ctx());
    } else if egui::Popup::is_id_open(ui.ctx(),id) {
        ui.ctx().data_mut(|data|data.insert_temp(scoped("floating_media_settings_rect"),response.response.rect));
    }
}

fn valid_close_hotkey(binding: Hotkey) -> bool {
    binding.valid() && !(binding.modifiers == 0 && binding.key == 0x7a) // F11 toggles fullscreen.
}
fn capture_active(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(scoped("floating_media_capture"))).unwrap_or(false)
}
fn set_capture(ctx: &egui::Context, enabled: bool) {
    ctx.data_mut(|data| {
        data.insert_temp(scoped("floating_media_capture"), enabled);
        data.remove::<String>(scoped("floating_media_capture_error"));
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
        ctx.data_mut(|data| data.insert_temp(scoped("floating_media_capture_error"),crate::localization::tr("请选择 Ctrl／Alt 组合键或功能键；F11 需组合键，F12 不可使用。").to_owned()));
    }
    None
}
/// Keep title and buttons together so dragging cannot promote the title over X.
fn music_style(ui: &mut egui::Ui) {
    ui.set_style(ui.ctx().style_of(egui::Theme::Dark));
    ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);
}

pub(super) fn menu_icon(ui: &egui::Ui, r: egui::Rect, icon_color: egui::Color32) {
    for y in [r.center().y - 4.0, r.center().y, r.center().y + 4.0] {
        ui.painter().line_segment(
            [egui::pos2(r.left(), y), egui::pos2(r.right(), y)],
            egui::Stroke::new(1.5_f32, icon_color),
        );
    }
}
fn title_bar(ctx: &egui::Context, bounds: egui::Rect, title: &str, visible: bool,audio:bool) -> bool {
    let icon_color=egui::Color32::WHITE;
    let passthrough=settings(ctx).passthrough_active();
    let size = egui::vec2((bounds.width() - 12.0).max(56.0), 28.0);
    egui::Area::new(scoped("floating_media_title"))
        .order(egui::Order::Foreground)
        .sense(egui::Sense::hover())
        .fixed_pos(bounds.min + egui::vec2(6.0, 6.0))
        .default_size(size)
        .constrain(false)
        .show(ctx, |ui| {
            if audio { music_style(ui); }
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
            let popup=ui.id().with("settings_popup");
            if !visible && !egui::Popup::is_id_open(ui.ctx(),popup) {
                return false;
            }
            if !passthrough && !audio {
                ui.painter().rect_filled(rect, 5.0, backdrop(egui::Color32::from_gray(28)));
            }
            let menu=ui.interact(menu_rect,ui.id().with("settings"),egui::Sense::click_and_drag());
            if menu.drag_started(){ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);}
            if menu.hovered()||menu.dragged(){ctx.set_cursor_icon(egui::CursorIcon::Grab);}
            let r=menu_rect.shrink(8.0);
            if audio && ctx.data(|data|data.get_temp::<bool>(scoped("floating_audio_loading"))).unwrap_or(false) {
                loading_ring(ui,menu_rect);
            }
            menu_icon(ui,r,icon_color);
            if menu.clicked(){egui::Popup::toggle_id(ui.ctx(), popup);set_capture(ctx,false);}
            ctx.data_mut(|data|{data.remove::<egui::Rect>(scoped("floating_media_settings_rect"));});
            settings_popup(ui,popup,&menu,audio,|ui|{
                let mut value=settings(ctx);
                let old=value.clone();
                crate::theme::small_toggle_switch(ui,crate::localization::tr("置顶"),&mut value.topmost);
                ui.horizontal(|ui|{
                    ui.label(crate::localization::tr("不透明度"));
                    ui.add(egui::DragValue::new(&mut value.opacity).range(20.0..=100.0).speed(1.0).max_decimals(0).suffix("%"));
                });
                if audio { audio_color_ui(ui, &mut value.audio_text); }
                ui.add_enabled_ui(cfg!(windows)&&value.topmost,|ui|{
                    crate::theme::small_toggle_switch(ui,crate::localization::tr("鼠标穿透"),&mut value.passthrough);
                });
                if let Some(error)=ctx.data(|data|data.get_temp::<String>(scoped("floating_media_settings_error"))){
                    ui.colored_label(egui::Color32::LIGHT_RED,crate::localization::tr("保存失败")).on_hover_text(error);
                }
                if let Some(error)=ctx.data(|data|data.get_temp::<String>(egui::Id::new("floating_media_hotkey_error"))){
                    ui.colored_label(egui::Color32::LIGHT_RED,crate::localization::tr("老板键不可用")).on_hover_text(error);
                }
                if let Some(error)=ctx.data(|data|data.get_temp::<String>(scoped("floating_media_capture_error"))){ui.colored_label(egui::Color32::LIGHT_RED,error);}
                // Keep the configurable shortcut as the final menu row.
                ui.horizontal(|ui|{
                    ui.label(crate::localization::tr("老板键"));
                    let label=if capture_active(ctx){crate::localization::tr("请按快捷键…").to_owned()}else{value.boss_hotkey.label()};
                    if ui.button(label).on_hover_text(crate::localization::tr("悬浮窗口存在时全局生效；设置时按 Esc 取消。")).clicked(){set_capture(ctx,!capture_active(ctx));}
                });
                if let Some(binding)=capture_binding(ctx){value.boss_hotkey=binding;}
                let passthrough_changed=old.passthrough!=value.passthrough;
                if passthrough_changed {egui::Popup::close_all(ui.ctx());set_capture(ctx,false);}
                if old!=value {
                    let error=WindowSettings::path().and_then(|path|{
                        let mut saved=value.clone();
                        if old.audio_text==value.audio_text && let Ok(latest)=WindowSettings::load_from(&path) {
                            saved.audio_text=latest.audio_text;
                        }
                        saved.save_to(&path)
                    }).err();
                    if let Some(error)=&error{crate::error_log::error("video/settings/save",error);}
                    ctx.data_mut(|data|{
                        let id=scoped("floating_media_settings_error");
                        data.remove::<String>(id);
                        if let Some(error)=error{data.insert_temp(id,error);}
                    });
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if value.topmost{egui::WindowLevel::AlwaysOnTop}else{egui::WindowLevel::Normal}));
                    ctx.data_mut(|data|{data.insert_temp(egui::Id::new("floating_media_shared_boss_binding"),value.boss_hotkey);data.insert_temp(scoped("floating_media_settings"),value);});
                    ctx.request_repaint();
                }
            });
            if !egui::Popup::is_id_open(ui.ctx(), popup) && capture_active(ctx) { set_capture(ctx,false); }
            if audio || !passthrough {
            let galley = egui::WidgetText::from(title).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                (drag_rect.width() - 16.0).max(1.0),
                egui::FontId::proportional(if audio{16.}else{12.}),
            );
            let pos = drag_rect.center() - galley.size() * 0.5;
            ui.painter().galley(pos, galley, icon_color);
            }
            let close = ui.interact(close_rect, ui.id().with("close"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::Default);
            let r = close_rect.shrink(8.0);
            let stroke = egui::Stroke::new(1.5_f32, icon_color);
            ui.painter()
                .line_segment([r.left_top(), r.right_bottom()], stroke);
            ui.painter()
                .line_segment([r.right_top(), r.left_bottom()], stroke);
            close
                .on_hover_text(crate::localization::tr(if audio{"返回页签播放"}else{"关闭悬浮窗口并暂停"}))
                .clicked()
        })
        .inner
}

#[derive(Clone)]
struct Placement {
    path: PathBuf,
    size: egui::Vec2,
    position: Option<egui::Pos2>,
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
    (preferred * scale + egui::Vec2::splat(if cfg!(windows) { 0.0 } else { 24.0 })).round()
}

pub(crate) fn show(
    ctx: &egui::Context,
    path: &Path,
    title: &str,
    video_size: Option<egui::Vec2>,
    audio_only: bool,
    mut render: impl FnMut(&mut egui::Ui),
) {
    let _scope=ViewScope::new(viewport_for(path));
    if ctx.data(|data|data.get_temp::<BossState>(boss_id())).is_some_and(|state|state.path!=path){ctx.data_mut(|data|{data.remove::<BossState>(boss_id());data.remove::<Geometry>(scoped("floating_media_geometry"));});}
    if ctx.data(|data|data.get_temp::<PathBuf>(owner_id())).as_deref()==Some(path) && hotkey::poll(ctx,settings(ctx).boss_hotkey,capture_active(ctx)) {
        toggle_boss(ctx);
    }
    let placement_id = scoped("floating_media_placement");
    let previous = ctx.data(|data| data.get_temp::<Placement>(placement_id));
    let fresh = previous
        .as_ref()
        .is_none_or(|placement| placement.path != path);
    let placement = if fresh {
        let monitor = ctx
            .input(|input| input.viewport().monitor_size)
            .unwrap_or(egui::vec2(1280.0, 800.0));
        let geometry = ctx.data(|data|data.get_temp::<Geometry>(scoped("floating_media_geometry")));
        let placement = Placement {
            path: path.to_owned(),
            size: geometry.as_ref().map_or_else(||if audio_only{egui::vec2(560.,260.)}else{initial_size(video_size, monitor)},|value|value.size),
            position: geometry.map(|value|value.position),
        };
        ctx.data_mut(|data| data.insert_temp(placement_id, placement.clone()));
        placement
    } else {
        previous.unwrap()
    };
    let native_title=format!("{title} · {:016x}",viewport().0.value());
    let mut builder = egui::ViewportBuilder::default()
        .with_title(&native_title)
        .with_decorations(false)
        .with_transparent(audio_only||!cfg!(windows))
        .with_resizable(true)
        .with_window_level(if settings(ctx).topmost {egui::WindowLevel::AlwaysOnTop}else{egui::WindowLevel::Normal})
        .with_inner_size(placement.size)
        .with_min_inner_size(if audio_only{egui::vec2(360.,if settings(ctx).passthrough_active(){56.}else{140.})}else{placement.size.min(egui::vec2(300.0, 200.0))});
    if let Some(position)=placement.position {builder=builder.with_position(position);}
    ctx.show_viewport_immediate(viewport(), builder, |viewport_ui, class| {
            let viewport_context=viewport_ui.ctx().clone();
            let child=&viewport_context;
        if child.input(|input|input.focused){child.data_mut(|data|data.insert_temp(owner_id(),path.to_owned()));}
        #[cfg(not(windows))]
        if hotkey::poll(child,settings(child).boss_hotkey,capture_active(child)) {toggle_boss(child);}
        if class == egui::ViewportClass::EmbeddedWindow {
            // The desktop backend supports native viewports. Retain an escape route on other backends.
            egui::Window::new(crate::localization::tr("独立窗口播放")).show(&mut *viewport_ui, |ui| {
                return_button(ui);
                render(ui);
            });
            return;
        }
        if fresh {
            child.send_viewport_cmd(egui::ViewportCommand::InnerSize(placement.size));
            child.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
            child.data_mut(|data|data.insert_temp(scoped("floating_media_native_passthrough"),false));
        }
        if child.input(|input| input.viewport().close_requested()) {
            if audio_only {return_to_tab(child);}else{close_and_pause(child);}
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
        if audio_only {
            let id=scoped("floating_audio_expanded_size");
            let saved=child.data(|data|data.get_temp::<egui::Vec2>(id));
            let locked=controls_locked(child);
            if locked&&saved.is_none(){
                let size=child.input(|input|input.viewport().inner_rect.map(|rect|rect.size())).unwrap_or(placement.size);
                child.data_mut(|data|data.insert_temp(id,size));
                child.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(360.,56.)));
                child.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(size.x,(size.y-84.).max(56.))));
            }else if !locked&&let Some(size)=saved{
                child.data_mut(|data|{data.remove::<egui::Vec2>(id);});
                child.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(360.,140.)));
                child.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }
        }
        if !is_fullscreen(child)&&child.input(|input|input.viewport().fullscreen!=Some(true)){
            if let Some(mut geometry)=child.input(|input|{let info=input.viewport();if info.minimized==Some(true){return None;}Some(Geometry{position:info.outer_rect?.min,size:info.inner_rect?.size()})}){
                if let Some(size)=child.data(|data|data.get_temp::<egui::Vec2>(scoped("floating_audio_expanded_size"))){geometry.size=size;}
                child.data_mut(|data|data.insert_temp(scoped("floating_media_geometry"),geometry));
            }
        }
        // Keep the client transparent even on the first frame or without acrylic.
        let background=if audio_only && !is_fullscreen(child) {
            egui::Color32::TRANSPARENT
        } else {ctx.style_of(egui::Theme::Dark).visuals.panel_fill};
        let frame = if audio_only {egui::Frame::NONE.fill(background)}else if is_fullscreen(child) || cfg!(windows) {
            egui::Frame::NONE.fill(egui::Color32::BLACK)
        } else {
            egui::Frame::NONE
                .fill(egui::Color32::TRANSPARENT)
                .outer_margin(12.0)
                .inner_margin(0.0)
                .corner_radius(12.0)
        };
        crate::egui_compat::CentralPanel::default()
            .frame(frame)
            .show(&mut *viewport_ui, |ui| {
                if audio_only{music_style(ui);}else{ui.visuals_mut().clone_from(&egui::Visuals::dark());}
                if !audio_only&&!is_fullscreen(child) {
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, egui::Color32::BLACK);
                }
                if audio_only {set_audio_loading(child,false);}
                ui.push_id(viewport(),|ui|{set_source(child,path);render(ui);});
            });
        let bounds = if is_fullscreen(child) || cfg!(windows) {
            child.content_rect()
        } else {
            child.content_rect().shrink(12.0)
        };
        if !is_fullscreen(child)
            && title_bar(child, bounds, title, audio_only||settings(child).passthrough_active() || fullscreen_controls_visible(child),audio_only)
        {
            if audio_only{return_to_tab(child);}else{close_and_pause(child);}
        }
        update_mouse_passthrough(child,bounds,&native_title,audio_only);
        if !is_fullscreen(child) {
            // Keep resize hit regions above transport controls, including both bottom corners.
            let video = video_size.filter(|v| !audio_only && v.is_finite() && v.x > 0. && v.y > 0.);
            if let Some(v) = video {
                let minimum = placement.size.min(egui::vec2(300., 200.));
                resize_regions(child, bounds, Some((v.x / v.y, minimum)));
            } else {
                resize_edges(child, bounds);
            }
            #[cfg(not(windows))]
            {
            let layer=egui::LayerId::new(
                egui::Order::Foreground,
                scoped("floating_media_rounding"),
            );
            child.move_to_top(layer);
            let painter = child.layer_painter(layer);
            painter.add(crate::render_system::video::rounded_clip_callback(
                bounds, 12.0, settings(child).opacity / 100.0,
            ));
            }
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

fn update_mouse_passthrough(ctx:&egui::Context,bounds:egui::Rect,title:&str,audio:bool){
    let enabled=settings(ctx).passthrough_active()&&!is_fullscreen(ctx);
    let button=egui::Rect::from_min_size(bounds.min+egui::vec2(6.0,6.0),egui::vec2(28.0,28.0));
    let close=egui::Rect::from_min_size(bounds.right_top()+egui::vec2(-34.0,6.0),egui::vec2(28.0,28.0));
    let popup=ctx.data(|data|data.get_temp::<egui::Rect>(scoped("floating_media_settings_rect")));
    let pass=enabled&&passthrough_at(native_cursor(ctx),button,close,popup);
    let id=scoped("floating_media_native_passthrough");
    let previous=ctx.data(|data|data.get_temp::<bool>(id)).unwrap_or(false);
    if previous!=pass {
        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(pass));
        ctx.data_mut(|data|data.insert_temp(id,pass));
    }
    if enabled {
        // Native cursor polling still works while winit no longer receives pointer events.
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    let material=settings(ctx);
    let style=if audio {ctx.style_of(egui::Theme::Dark)} else {ctx.global_style()};
    let visuals=&style.visuals;
    let tint=blur_tint(visuals.panel_fill,if audio {18.} else {0.});
    let active=maintain_layered_alpha(title,material.opacity,is_fullscreen(ctx),audio,visuals.dark_mode,tint,pass);
    let old=ctx.data(|data|data.get_temp::<bool>(scoped("floating_media_glass_active")));
    if old!=Some(active){ctx.data_mut(|data|data.insert_temp(scoped("floating_media_glass_active"),active));ctx.request_repaint();}
}

#[cfg(windows)]
pub(super) fn native_cursor(ctx:&egui::Context)->Option<egui::Pos2>{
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
fn maintain_layered_alpha(title:&str,opacity:f32,fullscreen:bool,glass:bool,dark:bool,tint:[u8;4],pass:bool)->bool{
    #[repr(C)] struct Margins { left:i32,right:i32,top:i32,bottom:i32 }
    #[link(name="dwmapi")] unsafe extern "system" {
        fn DwmSetWindowAttribute(window:*mut std::ffi::c_void,attribute:u32,value:*const i32,size:u32)->i32;
        fn DwmExtendFrameIntoClientArea(window:*mut std::ffi::c_void,margins:*const Margins)->i32;
    }
    use std::ffi::c_void;
    #[link(name="user32")] unsafe extern "system" {
        fn FindWindowW(class:*const u16,title:*const u16)->*mut c_void;
        fn GetWindowThreadProcessId(window:*mut c_void,pid:*mut u32)->u32;
        fn GetWindowLongPtrW(window:*mut c_void,index:i32)->isize;
        fn SetWindowLongPtrW(window:*mut c_void,index:i32,value:isize)->isize;
        fn SetWindowPos(window:*mut c_void,after:*mut c_void,x:i32,y:i32,width:i32,height:i32,flags:u32)->i32;
        fn GetLayeredWindowAttributes(window:*mut c_void,key:*mut u32,alpha:*mut u8,flags:*mut u32)->i32;
        fn SetLayeredWindowAttributes(window:*mut c_void,key:u32,alpha:u8,flags:u32)->i32;
    }
    let title:Vec<u16>=title.encode_utf16().chain(Some(0)).collect();
    unsafe{
        let window=FindWindowW(std::ptr::null(),title.as_ptr());
        if window.is_null(){return false;}
        let mut pid=0;GetWindowThreadProcessId(window,&mut pid);
        if pid!=std::process::id(){return false;}
        // Extending DWM glass across a frameless client can reveal native caption
        // buttons when winit retains the system-menu/min/max style bits.
        // Keep WS_THICKFRAME for resizing, but remove caption/system controls.
        let native_style=GetWindowLongPtrW(window,-16);
        let frameless=native_style & !(0x00c00000isize|0x00080000|0x00020000|0x00010000);
        if native_style!=frameless {
            SetWindowLongPtrW(window,-16,frameless);
            SetWindowPos(window,std::ptr::null_mut(),0,0,0,0,0x0001|0x0002|0x0004|0x0010|0x0020);
        }
        // A constant layered alpha of 255 can hide the per-pixel DWM surface.
        // Preserve the layered style while winit is using it for click-through.
        let target=if fullscreen {255} else {(opacity.clamp(20.0,100.0)*2.55).round() as u8};
        let style=GetWindowLongPtrW(window,-20);
        const LAYERED:isize=0x80000;
        const TRANSPARENT:isize=0x20;
        if glass && !fullscreen && target==255 && !pass && style & (LAYERED|TRANSPARENT)==LAYERED {
            SetWindowLongPtrW(window,-20,style & !LAYERED);
        } else if target<255 && style & LAYERED==0 {
            SetWindowLongPtrW(window,-20,style|LAYERED);
        }
        // Let DWM clip the full rectangular client surface and draw its outer shadow.
        let corner=if fullscreen {1} else {2};
        DwmSetWindowAttribute(window,33,&corner,4);
        // Disable the fixed-color system recipe before applying controllable tint.
        let backdrop=1;DwmSetWindowAttribute(window,38,&backdrop,4);
        let glass_active=light_blur(window,glass&&!fullscreen,tint);
        let dark=if dark{1}else{0};DwmSetWindowAttribute(window,20,&dark,4);
        let edge=if fullscreen {0} else if glass{-1}else{1};
        DwmExtendFrameIntoClientArea(window,&Margins{left:edge,right:edge,top:edge,bottom:edge});
        if target==255 && GetWindowLongPtrW(window,-20)&LAYERED==0{return glass_active;}
        let(mut key,mut alpha,mut flags)=(0,0,0);
        if GetLayeredWindowAttributes(window,&mut key,&mut alpha,&mut flags)==0||alpha!=target||flags!=2{
            SetLayeredWindowAttributes(window,0,target,2);
        }
        glass_active
    }
}
// Optional compositor appearance flag, resolved dynamically so unsupported
// systems retain normal DWM fallback. This never activates or focuses a window.
#[cfg(windows)]
unsafe fn light_blur(window:*mut std::ffi::c_void,enabled:bool,tint:[u8;4])->bool{
    use std::ffi::c_void;
    #[repr(C)] struct CompositionData{attribute:u32,data:*mut c_void,size:usize}
    #[link(name="kernel32")] unsafe extern "system" {
        fn GetModuleHandleW(name:*const u16)->*mut c_void;
        fn GetProcAddress(module:*mut c_void,name:*const u8)->*mut c_void;
    }
    type SetComposition=unsafe extern "system" fn(*mut c_void,*mut CompositionData)->i32;
    static ADDRESS:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
    let address=*ADDRESS.get_or_init(||unsafe{
        let name:Vec<u16>="user32.dll".encode_utf16().chain(Some(0)).collect();
        let module=GetModuleHandleW(name.as_ptr());
        if module.is_null(){0}else{GetProcAddress(module,c"SetWindowCompositionAttribute".as_ptr().cast()) as usize}
    });
    if address==0{return false;}
    let function:SetComposition=unsafe{std::mem::transmute(address)};
    let mut value=i32::from(enabled);
    let mut data=CompositionData{attribute:15,data:(&mut value as *mut i32).cast(),size:std::mem::size_of::<i32>()};
    let _=unsafe{function(window,&mut data)};
    #[repr(C)] struct AccentPolicy{state:i32,flags:i32,color:u32,animation:i32}
    let mut accent=AccentPolicy{state:if enabled{4}else{0},flags:0,color:u32::from_le_bytes(tint),animation:0};
    let mut data=CompositionData{attribute:19,data:(&mut accent as *mut AccentPolicy).cast(),size:std::mem::size_of::<AccentPolicy>()};
    unsafe{function(window,&mut data)!=0&&enabled}
}
#[cfg(not(windows))]
fn maintain_layered_alpha(_title:&str,_opacity:f32,_fullscreen:bool,_glass:bool,_dark:bool,_tint:[u8;4],_pass:bool)->bool{false}

fn blur_tint(color:egui::Color32,opacity:f32)->[u8;4]{
    let opacity=if opacity.is_finite(){opacity.clamp(0.,100.)}else{55.};
    // Zero alpha disables legacy acrylic on some Windows versions; 1/255 is
    // the lightest tint that keeps the blur recipe alive.
    [color.r(),color.g(),color.b(),((opacity*2.55).round() as u8).max(1)]
}

pub(super) fn resize_edges(ctx: &egui::Context, r: egui::Rect) {
    resize_regions(ctx, r, None);
}

fn constrained_size(size: egui::Vec2, ratio: f32, minimum: egui::Vec2, axis: egui::Vec2) -> egui::Vec2 {
    let margin = egui::Vec2::splat(if cfg!(windows) { 0. } else { 24. });
    let unit = egui::vec2(ratio, 1.);
    // Project corner drags onto the aspect diagonal. Edges use only their own axis.
    let active = unit * axis.abs();
    let height = (size - margin).dot(active) / active.length_sq();
    let min = (minimum - margin) / unit;
    unit * height.max(min.x).max(min.y).max(1.) + margin
}

#[derive(Clone, Copy)]
struct VideoDrag {
    start: egui::Rect,
    press: egui::Pos2,
    axis: egui::Vec2,
}

fn resize_regions(ctx: &egui::Context, r: egui::Rect, video: Option<(f32, egui::Vec2)>) {
    use egui::ResizeDirection::*;
    let drag_id = scoped("video_resize_drag");
    let window = video.and_then(|_| ctx.input(|i| {
        let v = i.viewport();
        if v.fullscreen == Some(true) || v.minimized == Some(true) || v.maximized == Some(true) {
            return None;
        }
        Some((v.outer_rect?.min, v.inner_rect?))
    }));
    if let (Some((ratio, minimum)), Some((origin, inner))) = (video, window) {
        let drag = ctx.data(|d| d.get_temp::<VideoDrag>(drag_id));
        let (down, pointer) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos()));
        if drag.is_some() && !down {
            ctx.data_mut(|d| d.remove::<VideoDrag>(drag_id));
        }
        if let (Some(VideoDrag { start, press, axis }), Some(pointer)) = (drag, pointer) {
            // Screen coordinates keep the opposite edge fixed when moving the origin.
            let delta = inner.min + pointer.to_vec2() - press;
            let size = constrained_size(start.size() + delta * axis, ratio, minimum, axis);
            let position = start.min + (start.size() - size) * (-axis).max(egui::Vec2::ZERO);
            if position != origin {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(position));
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        } else {
            // Restore geometry and late video metadata can both change the aspect.
            let size = constrained_size(inner.size(), ratio, minimum, egui::Vec2::splat(1.));
            if (size - inner.size()).length() * ctx.pixels_per_point() > 1. {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }
        }
    }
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
        egui::Area::new(egui::Id::new(("floating_media_resize", ctx.viewport_id(), index)))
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
                    if video.is_none() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
                    } else if let (Some((origin, inner)), Some(pointer)) = (window, response.interact_pointer_pos()) {
                        let axis = match direction {
                            NorthWest => (-1., -1.), North => (0., -1.), NorthEast => (1., -1.),
                            West => (-1., 0.), East => (1., 0.),
                            SouthWest => (-1., 1.), South => (0., 1.), SouthEast => (1., 1.),
                        };
                        let drag = VideoDrag {
                            start: egui::Rect::from_min_size(origin, inner.size()),
                            press: inner.min + pointer.to_vec2(),
                            axis: egui::vec2(axis.0, axis.1),
                        };
                        ctx.data_mut(|d| d.insert_temp(drag_id, drag));
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn video_resize_preserves_content_ratio_and_minimum() {
        let margin = if cfg!(windows) { 0. } else { 24. };
        for ratio in [16./9., 9./16., 4./3.] {
            for axis in [egui::vec2(-1., 0.), egui::vec2(0., 1.), egui::vec2(1., -1.)] {
                for size in [egui::vec2(800., 700.), egui::Vec2::ZERO] {
                    let result = super::constrained_size(size, ratio, egui::vec2(300., 200.), axis);
                    assert!(result.x >= 299.99 && result.y >= 199.99);
                    assert!(((result.x - margin) / (result.y - margin) - ratio).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn legacy_window_preferences_enable_glass_without_changing_whole_window_opacity(){
        let settings:super::WindowSettings=serde_json::from_str(r#"{"opacity":75,"topmost":true}"#).unwrap();
        assert_eq!(settings.opacity,75.);
        assert_eq!(settings.audio_text,None);
        let custom=WindowSettings{audio_text:Some([0,42,255]),..settings};
        let restored:WindowSettings=serde_json::from_slice(&serde_json::to_vec(&custom).unwrap()).unwrap();
        assert_eq!(restored.audio_text,Some([0,42,255]));
        let settings:super::WindowSettings=serde_json::from_str(r#"{"opacity":75,"topmost":true,"glass":false,"background_opacity":80}"#).unwrap();
        let roundtrip:super::WindowSettings=serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert_eq!(roundtrip,settings);
    }
    use super::*;
    #[test]
    fn passthrough_corner_hover_does_not_wake_controls_and_unlock_restores_them(){
        let ctx=egui::Context::default();let _view=ViewScope::new(egui::ViewportId::ROOT);
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings{topmost:true,passthrough:true,..Default::default()}));
        for pos in [egui::pos2(25.0,25.0),egui::pos2(475.0,25.0)] {
            let _=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(500.0,300.0))),events:vec![egui::Event::PointerMoved(pos)],..Default::default()},|ctx|{
                keep_controls_visible(ctx);assert!(controls_locked(ctx));assert!(!fullscreen_controls_visible(ctx));
            });
        }
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings{topmost:true,passthrough:false,..Default::default()}));
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput{events:vec![egui::Event::PointerMoved(egui::pos2(25.0,25.0))],..Default::default()},|ctx|{assert!(!controls_locked(ctx));assert!(fullscreen_controls_visible(ctx));});
    }
    #[test]
    fn shared_boss_hides_all_windows_and_restores_individual_resume_states(){
        let ctx=egui::Context::default();let a=PathBuf::from("a.mp4");let b=PathBuf::from("b.mp4");
        attach(&ctx,a.clone());attach(&ctx,b.clone());
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput::default(),|ctx|{set_fullscreen_for(ctx,viewport_for(&a),true);toggle_boss(ctx);});
        let mut hidden=Vec::new();while let Some(event)=take_boss_action(&ctx){assert!(event.1);hidden.push(event.0);}
        assert_eq!(hidden.len(),2);assert!(hidden.contains(&a)&&hidden.contains(&b));
        boss_resume_state(&ctx,&a,true);boss_resume_state(&ctx,&b,false);
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput::default(),toggle_boss);
        let mut restored=Vec::new();while let Some(event)=take_boss_action(&ctx){assert!(!event.1);restored.push(event);}
        assert!(restored.contains(&(a.clone(),false,true)));assert!(restored.contains(&(b.clone(),false,false)));
        assert!(ctx.data(|data|data.get_temp::<bool>(egui::Id::new(("media_fullscreen",viewport_for(&a))))).unwrap());
        let _scope=ViewScope::new(viewport_for(&a));assert!(!boss_hidden(&ctx));
    }
    #[test]
    fn returning_to_tab_and_reopening_restores_window_geometry() {
        let ctx=egui::Context::default();
        let path=PathBuf::from("remember-window.mp4");
        let id=viewport_for(&path);
        attach(&ctx,path.clone());
        {
            let _scope=ViewScope::new(id);
            ctx.data_mut(|data|data.insert_temp(scoped("floating_media_geometry"),Geometry{position:egui::pos2(140.0,220.0),size:egui::vec2(780.0,450.0)}));
            return_to_tab(&ctx);
        }
        assert!(!contains(&ctx,&path));
        assert_eq!(take_return(&ctx),Some(path.clone()));
        attach(&ctx,path.clone());
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput::default(),|ctx|show(ctx,&path,"Remember window",Some(egui::vec2(1920.0,1080.0)),false,|_|{}));
        let _scope=ViewScope::new(id);
        let placement=ctx.data(|data|data.get_temp::<Placement>(scoped("floating_media_placement"))).unwrap();
        assert_eq!(placement.position,Some(egui::pos2(140.0,220.0)));
        assert_eq!(placement.size,egui::vec2(780.0,450.0));
    }
    #[test]
    fn independent_windows_restore_previous_fullscreen_and_close_only_selected(){
        let ctx=egui::Context::default();
        let a=PathBuf::from("first.mp4");let b=PathBuf::from("second.mp4");
        attach(&ctx,a.clone());attach(&ctx,b.clone());
        let av=viewport_for(&a);let bv=viewport_for(&b);assert_ne!(av,bv);
        let geometry=Geometry{position:egui::pos2(100.0,200.0),size:egui::vec2(640.0,360.0)};
        ctx.data_mut(|data|data.insert_temp(egui::Id::new(("floating_media_geometry",av)),geometry));
        ctx.set_embed_viewports(false);
        let output=crate::egui_compat::run_headless(&ctx, egui::RawInput::default(),|ctx| {
            ctx.show_viewport_deferred(av,egui::ViewportBuilder::default(),|_,_|{});
            ctx.show_viewport_deferred(bv,egui::ViewportBuilder::default(),|_,_|{});
            set_fullscreen_for(ctx,av,true);
            set_fullscreen_for(ctx,bv,true);
            assert!(!ctx.data(|data|data.get_temp::<bool>(egui::Id::new(("media_fullscreen",av)))).unwrap());
            assert!(ctx.data(|data|data.get_temp::<bool>(egui::Id::new(("media_fullscreen",bv)))).unwrap());
        });
        let commands=&output.viewport_output.get(&av).unwrap().commands;
        assert!(commands.iter().any(|command|matches!(command,egui::ViewportCommand::Fullscreen(false))));
        assert!(commands.iter().any(|command|matches!(command,egui::ViewportCommand::OuterPosition(position) if *position==egui::pos2(100.0,200.0))));
        assert!(commands.iter().any(|command|matches!(command,egui::ViewportCommand::InnerSize(size) if *size==egui::vec2(640.0,360.0))));
        dismiss_path(&ctx,&a);assert_eq!(owners(&ctx),vec![b.clone()]);
        assert!(ctx.data(|data|data.get_temp::<bool>(egui::Id::new(("media_fullscreen",bv)))).unwrap());
        {let _scope=ViewScope::new(bv);close_and_pause(&ctx);}
        assert_eq!(take_pause(&ctx),Some(b));assert!(owners(&ctx).is_empty());
    }
    #[test]
    fn viewport_scopes_keep_window_settings_and_geometry_independent(){
        let ctx=egui::Context::default();let a=viewport_for(Path::new("a.mp4"));let b=viewport_for(Path::new("b.mp4"));
        {let _scope=ViewScope::new(a);ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings{opacity:42.0,..Default::default()}));}
        {let _scope=ViewScope::new(b);ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings{opacity:80.0,..Default::default()}));assert_eq!(settings(&ctx).opacity,80.0);}
        {let _scope=ViewScope::new(a);assert_eq!(settings(&ctx).opacity,42.0);}
    }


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
        let changed=WindowSettings{topmost:false,opacity:42.0,passthrough:false,boss_hotkey:Hotkey{modifiers:3,key:0x58},..Default::default()};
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
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings{topmost:true,passthrough:true,..Default::default()}));
        let bounds=egui::Rect::from_min_size(egui::pos2(12.0,12.0),egui::vec2(616.0,336.0));
        let frame=|events|crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(640.0,360.0))),events,..Default::default()},|ctx|{assert!(!title_bar(ctx,bounds,"Sample video.mp4",true,false));});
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
        assert!(egui::Popup::is_any_open(&ctx),"Click opens settings");
        egui::Popup::close_all(&ctx);
        frame(vec![]);
        frame(vec![button(start,true)]);
        let end=start+egui::vec2(40.0,0.0);
        let moved=frame(vec![egui::Event::PointerMoved(end)]);
        assert!(moved.viewport_output.values().any(|viewport|viewport.commands.iter().any(|command|matches!(command,egui::ViewportCommand::StartDrag))),"Dragging the menu initiates native movement");
        frame(vec![button(end,false)]);
        assert!(!egui::Popup::is_any_open(&ctx),"Drag must not open settings");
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
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings{topmost:true,passthrough:true,..Default::default()}));
        let bounds=egui::Rect::from_min_size(egui::pos2(12.0,12.0),egui::vec2(616.0,336.0));
        let frame=|events|{
            let mut closed=false;
            let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(640.0,360.0))),events,..Default::default()},|ctx|{ctx.set_cursor_icon(egui::CursorIcon::None);closed=title_bar(ctx,bounds,"Sample video.mp4",true,false);});
            (closed,output)
        };
        frame(vec![]); frame(vec![]);
        let pos=bounds.right_top()+egui::vec2(-20.0,20.0);
        let button=|pressed|egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE};
        let (_,hover_output)=frame(vec![egui::Event::PointerMoved(pos)]);
        assert_eq!(hover_output.platform_output.cursor_icon,egui::CursorIcon::Default);
        frame(vec![button(true)]);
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
            let _ = crate::egui_compat::run_headless(&ctx, egui::RawInput{events:vec![egui::Event::ModifiersChanged(modifiers),egui::Event::Key{key,physical_key:None,pressed:true,repeat:false,modifiers}],..Default::default()},|ctx|{binding=capture_binding(ctx);}); binding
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
        let ctx=egui::Context::default();let path=PathBuf::from("movie.mp4");let _scope=ViewScope::new(viewport_for(&path));attach(&ctx,path.clone());
        ctx.data_mut(|data|{data.insert_temp(owner_id(),path.clone());data.insert_temp(scoped("floating_media_geometry"),Geometry{position:egui::pos2(100.0,200.0),size:egui::vec2(640.0,360.0)});});
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput::default(),|ctx|toggle_boss(ctx));
        assert!(boss_hidden(&ctx));assert_eq!(owner(&ctx),Some(path.clone()));assert_eq!(take_boss_action(&ctx),Some((path.clone(),true,false)));assert!(take_pause(&ctx).is_none());
        boss_resume_state(&ctx,&path,true);
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput::default(),|ctx|toggle_boss(ctx));
        assert!(!boss_hidden(&ctx));assert_eq!(owner(&ctx),Some(path.clone()));assert_eq!(take_boss_action(&ctx),Some((path,false,true)));
        let geometry=ctx.data(|data|data.get_temp::<Geometry>(scoped("floating_media_geometry"))).unwrap();assert_eq!(geometry.position,egui::pos2(100.0,200.0));assert_eq!(geometry.size,egui::vec2(640.0,360.0));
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
            let body = size - egui::Vec2::splat(if cfg!(windows) {0.0} else {24.0});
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
        // Isolate drag behavior from the saved user passthrough setting.
        ctx.data_mut(|data|data.insert_temp(scoped("floating_media_settings"),WindowSettings::default()));
        let bounds = egui::Rect::from_min_size(egui::pos2(12.0, 12.0), egui::vec2(616.0, 336.0));
        let frame = |events: Vec<egui::Event>| {
            let mut closed = false;
            let output = crate::egui_compat::run_headless(&ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(640.0, 360.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    closed |= title_bar(ctx, bounds, "Sample video.mp4", true,false);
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
