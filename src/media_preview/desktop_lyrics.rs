use super::{Preview, floating, lyrics::DesktopLines};
use crate::localization::tr;
use eframe::egui::*;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct StylePrefs {
    bg: [u8; 3],
    fg: [u8; 3],
    border: [u8; 3],
    transparency: u8,
    lyric_opacity: u8,
    outline: bool,
    marquee: bool,
    passthrough: bool,
    font: f32,
    size: [f32; 2],
    position: Option<[f32; 2]>,
}
impl Default for StylePrefs {
    fn default() -> Self {
        Self {
            bg: [15, 19, 30],
            fg: [255, 255, 255],
            border: [10, 14, 24],
            transparency: 55,
            lyric_opacity: 100,
            outline: true,
            marquee: false,
            passthrough: false,
            font: 24.,
            size: [0., 56.],
            position: None,
        }
    }
}
fn file() -> Option<PathBuf> {
    Some(crate::last_open_dir_config_path()?.with_file_name("desktop_lyrics.json"))
}
#[derive(Clone)]
struct Bar {
    #[cfg(windows)]
    passing: bool,
    #[cfg(windows)]
    alpha_pending: bool,
    #[cfg(windows)]
    border_configured: bool,
    prefs: StylePrefs,
    // Keep builder geometry stable. Feeding observed bounds back into the builder
    // emits move/resize commands that compete with native dragging and DPI rounding.
    initial_bounds: Rect,
    settings: bool,
    volume_hover: Option<std::time::Instant>,
    drag_anchor: Option<(Pos2,Pos2)>,
    saved_prefs: Option<StylePrefs>,
    bounds_checked: std::time::Instant,
    display_areas: Vec<Rect>,
    display_checked: std::time::Instant,
}

// egui-winit enables winit's undecorated shadow on Windows. Its WM_NCCALCSIZE
// handler offsets both vertical bounds by 1px even when DWM shadows are off.
#[cfg(windows)]
unsafe extern "system" fn lyric_client_rect(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    _: usize,
) -> isize {
    use windows_sys::Win32::UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass},
        WindowsAndMessaging::{IsZoomed, WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCDESTROY, WM_NCPAINT},
    };
    if msg == WM_NCCALCSIZE && w != 0 && unsafe { IsZoomed(hwnd) } == 0 {
        // Use the full proposed window rectangle, including the top row.
        return 0;
    }
    // DWM non-client rendering is disabled for this transparent bar. Prevent
    // DefWindowProc from painting a classic caption during activation changes.
    if msg == WM_NCPAINT {
        return 0;
    }
    if msg == WM_NCACTIVATE {
        return 1;
    }
    if msg == WM_NCDESTROY {
        unsafe { RemoveWindowSubclass(hwnd, Some(lyric_client_rect), id) };
    }
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}

// Windows 11 can draw a one-pixel outline even with decorations disabled.
// Leave native resizing intact and paint the hover hint inside the client.
#[cfg(windows)]
fn configure_system_frame(title: &str, initialize_alpha: bool) -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::UI::{
        Shell::{GetWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
        },
    };
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn GetWindowThreadProcessId(window: *mut c_void, pid: *mut u32) -> u32;
        fn SetLayeredWindowAttributes(window: *mut c_void, key: u32, alpha: u8, flags: u32) -> i32;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            window: *mut c_void,
            attribute: u32,
            value: *const i32,
            size: u32,
        ) -> i32;
    }
    const DWMWA_NCRENDERING_POLICY: u32 = 2;
    const DWMNCRP_DISABLED: i32 = 1;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: i32 = 1;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_COLOR_NONE: i32 = -2;
    let name: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), name.as_ptr());
        let mut pid = 0;
        if hwnd.is_null()
            || GetWindowThreadProcessId(hwnd, &mut pid) == 0
            || pid != std::process::id()
        {
            return false;
        }
        // Older Windows versions may not support this attribute. Don't retry every frame.
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &DWMWA_COLOR_NONE, 4);
        // Suppress DWM's non-client shadow and corner clipping on the bar only.
        // Keep WS_THICKFRAME so dragging the resize handles continues to work.
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_DONOTROUND, 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_NCRENDERING_POLICY, &DWMNCRP_DISABLED, 4);
        const LYRIC_FRAME: usize = 0x4c52;
        let mut data = 0;
        if GetWindowSubclass(hwnd, Some(lyric_client_rect), LYRIC_FRAME, &mut data) == 0
            && SetWindowSubclass(hwnd, Some(lyric_client_rect), LYRIC_FRAME, 0) != 0
        {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
        !initialize_alpha || SetLayeredWindowAttributes(hwnd, 0, 255, 2) != 0
    }
}
fn state_id() -> Id {
    Id::new("desktop_lyric_settings")
}
fn owner_id() -> Id {
    Id::new("desktop_lyric_source")
}
pub(crate) fn owner(ctx: &Context) -> Option<PathBuf> {
    ctx.data(|d| d.get_temp(owner_id()))
}
pub(crate) fn close(ctx: &Context) {
    ctx.data_mut(|d| {
        d.remove::<PathBuf>(owner_id());
        d.remove::<Bar>(state_id());
    });
    ctx.request_repaint_of(ViewportId::ROOT);
}
pub(super) fn button(ui: &mut Ui, path: &Path) {
    let key = ui
        .ctx()
        .data(|d| d.get_temp::<PathBuf>(Id::new("media_presentation_source")))
        .unwrap_or_else(|| path.to_owned());
    let active = owner(ui.ctx()).as_ref() == Some(&key);
    let response = ui.add_sized([28., 28.], Button::new("").selected(active));
    let c = response.rect.center();
    let ink = ui
        .style()
        .interact_selectable(&response, active)
        .text_color();
    let p = ui.painter();
    p.rect_stroke(
        Rect::from_center_size(c, vec2(18., 14.)),
        3.,
        Stroke::new(1.3, ink),
        StrokeKind::Inside,
    );
    for (y, w) in [(-2., 5.), (2., 3.)] {
        p.line_segment([c + vec2(-w, y), c + vec2(w, y)], Stroke::new(1.5, ink));
    }
    if response.on_hover_text(tr("桌面歌词")).clicked() {
        if active {
            close(ui.ctx())
        } else {
            ui.ctx().data_mut(|d| d.insert_temp(owner_id(), key));
            ui.ctx().request_repaint_of(ViewportId::ROOT);
        }
    }
}
fn color(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

fn paint_vertical(ui: &Ui, r: Rect, lines: &DesktopLines<'_>, style: &StylePrefs) {
    let size=style.font.min(r.height()*0.7);
    let pitch=size*1.65;
    let fade=r.height()>=pitch*3.;
    let shift=pitch*lines.slide_remaining;
    let painter=ui.painter().with_clip_rect(r);
    let draw=|text:&str,offset:isize| {
        let y=r.center().y+offset as f32*pitch+shift;
        if y+pitch*0.5<r.top() || y-pitch*0.5>r.bottom(){return;}
        let text=text.chars().take(512).collect::<String>();
        let galley=painter.layout_no_wrap(text,FontId::proportional(size),Color32::PLACEHOLDER);
        let pos=pos2(r.center().x-galley.size().x*0.5,y-galley.size().y*0.5);
        let opacity=style.lyric_opacity as f32/100.*if offset==0{1.}else{0.54};
        let paint=|clip:Rect,alpha:f32|{
            let p=painter.with_clip_rect(clip.intersect(r));
            if style.outline{
                for (x,y) in [(-1.,0.),(1.,0.),(0.,-1.),(0.,1.),(-1.,-1.),(1.,1.),(-1.,1.),(1.,-1.)]{
                    p.galley(pos+vec2(x,y),galley.clone(),color(style.border).gamma_multiply(opacity*alpha));
                }
            }
            p.galley(pos,galley.clone(),color(style.fg).gamma_multiply(opacity*alpha));
        };
        if fade {
            let edge=pitch.min(r.height()*0.25);
            paint(Rect::from_min_max(pos2(r.left(),r.top()+edge),pos2(r.right(),r.bottom()-edge)),1.);
            for i in 0..24 {
                let a=i as f32/24.;let b=(i+1) as f32/24.;
                for (lo,hi) in [(r.top()+edge*a,r.top()+edge*b),(r.bottom()-edge*b,r.bottom()-edge*a)]{
                    if hi>=pos.y-2. && lo<=pos.y+galley.size().y+2. {
                        paint(Rect::from_min_max(pos2(r.left(),lo),pos2(r.right(),hi)),(a+b)*0.5);
                    }
                }
            }
        }else{paint(r,1.);}
    };
    draw(&lines.current,0);
    let count=(r.height()/pitch).ceil() as usize+2;
    for (i,(_,text)) in lines.before.iter().rev().take(count).enumerate(){draw(text,-(i as isize)-1);}
    for (i,(_,text)) in lines.after.iter().take(count).enumerate(){draw(text,i as isize+1);}
}

fn paint_lines(ui: &Ui, r: Rect, lines: &DesktopLines<'_>, style: &StylePrefs) {
    if !style.marquee {
        paint_vertical(ui,r,lines,style);
        return;
    }
    let p = ui.painter().with_clip_rect(r);
    let size = style.font.min(r.height() * 0.7);
    let moving = style.marquee && (!lines.before.is_empty() || !lines.after.is_empty());
    let layout = |line: &str, current: bool| {
        let text = line.chars().take(512).collect::<String>();
        let font = FontId::proportional(if current || moving { size } else { size * 0.82 });
        let mut galley = p.layout_no_wrap(text.clone(), font, Color32::PLACEHOLDER);
        if current && !moving && galley.size().x > r.width() {
            let scale = r.width() / galley.size().x;
            galley = p.layout_no_wrap(
                text,
                FontId::proportional((size * scale).max(12.)),
                Color32::PLACEHOLDER,
            );
        }
        galley
    };
    let draw = |galley: std::sync::Arc<Galley>, left: f32, current: bool| {
        let pos = pos2(left, r.center().y - galley.size().y * 0.5);
        let alpha = (style.lyric_opacity as f32 / 100.) * if current { 1. } else { 0.54 };
        // Keep cached galleys untouched. Fade with disjoint clipping strips.
        let width = (size * 3.).min(r.width() * 0.18);
        let paint = |clip: Rect, opacity: f32| {
            let painter = p.with_clip_rect(clip.intersect(r));
            if style.outline {
                for (dx, dy) in [
                    (-1., 0.),
                    (1., 0.),
                    (0., -1.),
                    (0., 1.),
                    (-1., -1.),
                    (1., 1.),
                    (-1., 1.),
                    (1., -1.),
                ] {
                    painter.galley(
                        pos + vec2(dx, dy),
                        galley.clone(),
                        color(style.border).gamma_multiply(alpha * opacity),
                    );
                }
            }
            painter.galley(
                pos,
                galley.clone(),
                color(style.fg).gamma_multiply(alpha * opacity),
            );
        };
        if moving && width > 0. {
            paint(
                Rect::from_min_max(
                    pos2(r.left() + width, r.top()),
                    pos2(r.right() - width, r.bottom()),
                ),
                1.,
            );
            for i in 0..24 {
                let t0 = i as f32 / 24.;
                let t1 = (i + 1) as f32 / 24.;
                for (lo, hi) in [
                    (r.left() + width * t0, r.left() + width * t1),
                    (r.right() - width * t1, r.right() - width * t0),
                ] {
                    if hi >= left - 2. && lo <= left + galley.size().x + 2. {
                        paint(
                            Rect::from_min_max(pos2(lo, r.top()), pos2(hi, r.bottom())),
                            (t0 + t1) * 0.5,
                        );
                    }
                }
            }
        } else {
            paint(r, 1.);
        }
    };
    let center = layout(&lines.current, true);
    let half = center.size().x * 0.5;
    let gap = (size * 1.3).clamp(16., 32.);
    // Use equal font metrics across the handoff so the next line lands at center.
    let shift = if moving && lines.slide_remaining > 0. {
        lines.before.last().map_or(0., |(_, previous)| {
            (half + gap + layout(previous, false).size().x * 0.5) * lines.slide_remaining
        })
    } else {
        0.
    };
    let anchor = r.center().x + shift;
    draw(center, anchor - half, true);
    let fill = |left: bool, entries: &mut dyn Iterator<Item = &(f64, String)>| {
        let mut used = half;
        for (_, text) in entries {
            let remaining = if left {
                anchor - r.left()
            } else {
                r.right() - anchor
            };
            if used + gap >= remaining {
                break;
            }
            if !moving && text.is_empty() {
                continue;
            }
            let line = layout(text, false);
            let width = line.size().x;
            if !moving && used + gap + width + 2. > remaining {
                break;
            }
            let x = if left {
                anchor - used - gap - width
            } else {
                anchor + used + gap
            };
            draw(line, x, false);
            used += gap + width;
        }
    };
    fill(true, &mut lines.before.iter().rev());
    fill(false, &mut lines.after.iter());
}

fn compact_color(ui: &mut Ui, rgb: &mut [u8; 3]) {
    use eframe::egui::color_picker::{Alpha, color_picker_color32};
    let mut value = color(*rgb);
    let swatch = ui.add_sized(
        [36., 20.],
        Button::new("")
            .fill(value)
            .stroke(ui.visuals().widgets.inactive.fg_stroke),
    );
    let available = ui.ctx().content_rect().size();
    let side = (available.y - 120.)
        .min(available.x - 32.)
        .clamp(110., 178.);
    Popup::menu(&swatch)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().slider_width = side;
            ui.spacing_mut().item_spacing.y = 4.;
            ScrollArea::both()
                .max_width((available.x - 24.).max(110.))
                .max_height((available.y - 24.).max(110.))
                .show(ui, |ui| {
                    if color_picker_color32(ui, &mut value, Alpha::Opaque) {
                        *rgb = [value.r(), value.g(), value.b()];
                    }
                });
        });
}

#[derive(Default)]
pub(crate) struct Transport {
    pub path: PathBuf,
    pub tracks: Option<super::audio_mini::State>,
    #[cfg(windows)]
    pub controls: Option<crate::tray::Controls>,
    #[cfg(windows)]
    pub action: Option<crate::tray::Action>,
}

#[cfg(windows)]
pub(crate) fn settings_open(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<Bar>(state_id()))
        .is_some_and(|bar| bar.settings)
}

fn footer(
    ui: &mut Ui,
    bar: &mut Bar,
    mut player: Option<&mut Preview>,
    transport: &mut Transport,
    exit: &mut bool,
) {
    let (position, duration) = player
        .as_deref()
        .map_or((0., 0.), |p| (p.position_now(), p.transport_duration()));
    let enabled = duration.is_finite()
        && duration > 0.
        && !transport.path.as_os_str().is_empty()
        && player.as_deref().is_some_and(|p| {
            !p.episode_seek_pending() && !p.network_refresh_pending && !p.trim.is_open()
        });
    let max = if enabled { duration } else { 1. };
    let id = ui.make_persistent_id(("lyrics_seek", &transport.path));
    let pending = ui.ctx().data(|d| d.get_temp::<f64>(id));
    let mut target = if enabled {
        pending.unwrap_or(position).clamp(0., max)
    } else {
        0.
    };
    let response = ui
        .push_id(id, |ui| {
            ui.spacing_mut().slider_width = ui.available_width();
            crate::theme::slider(
                ui,
                enabled,
                Slider::new(&mut target, 0.0..=max)
                    .show_value(false)
                    .smart_aim(false),
            )
        })
        .inner;
    let dragging = enabled && response.is_pointer_button_down_on();
    if dragging {
        ui.ctx().data_mut(|d| d.insert_temp(id, target));
    } else {
        ui.ctx().data_mut(|d| d.remove::<f64>(id));
        if enabled
            && (response.changed()
                || response.clicked()
                || (pending.is_some() && ui.input(|i| i.pointer.primary_released())))
            && let Some(p) = player.as_deref_mut()
        {
            p.playlist_seek(ui.ctx(), &transport.path, target);
            ui.ctx().request_repaint_of(ViewportId::ROOT);
        }
    }
    let label = format!(
        "{} / {}",
        super::time_seconds(if enabled { target } else { position }),
        if duration > 0. {
            super::time_seconds(duration)
        } else {
            "--:--:--".into()
        }
    );
    if dragging {
        response.show_tooltip_text(label);
    } else {
        response.on_hover_text(label);
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.add_space(((ui.available_width() - 198.) * 0.5).max(0.));
        #[cfg(windows)]
        {
            use crate::{
                icons::{self, Icon},
                tray::Action,
            };
            let c = transport.controls.unwrap_or_default();
            let toggle = if c.playing {
                (Icon::Pause, tr("暂停"))
            } else {
                (Icon::Play, tr("播放"))
            };
            for (enabled, icon, label, action) in [
                (c.previous, Icon::Previous, tr("上一首"), Action::Previous),
                (
                    transport.controls.is_some(),
                    toggle.0,
                    toggle.1,
                    Action::Toggle,
                ),
                (c.next, Icon::Next, tr("下一首"), Action::Next),
            ] {
                if ui
                    .add_enabled_ui(enabled, |ui| icons::button(ui, icon, label))
                    .inner
                    .clicked()
                {
                    transport.action = Some(action);
                }
            }
        }
        if let Some(p) = player {
            let before = (p.volume, p.remembered_volume);
            super::volume_control(
                ui,
                Path::new("desktop_lyrics_volume"),
                &mut p.volume,
                &mut p.remembered_volume,
                &mut bar.volume_hover,
                None,
            );
            if before != (p.volume, p.remembered_volume) {
                p.sync_output_volume();
            }
        }
        let mut empty = super::audio_mini::State::default();
        let tracks = transport.tracks.as_mut().unwrap_or(&mut empty);
        ui.add_enabled_ui(!tracks.items.is_empty(), |ui| {
            let mode = ui.add_sized([28., 28.], Button::new(""));
            super::audio_mini::mode_button(ui, mode, tracks);
            let list = ui.add_sized([28., 28.], Button::new(""));
            super::audio_mini::track_button(ui, list, tracks);
        });
    });
    ui.vertical_centered(|ui| {
        if ui
            .add(Button::new(tr("关闭桌面歌词")).min_size(vec2(0., 28.)))
            .clicked()
        {
            *exit = true;
        }
    });
}

fn options(
    ctx: &Context,
    bar: &mut Bar,
    exit: &mut bool,
    mut player: Option<&mut Preview>,
    transport: &mut Transport,
) {
    let builder = ViewportBuilder::default()
        .with_title(tr("桌面歌词"))
        .with_inner_size([370., 468.])
        .with_min_inner_size([320., 458.])
        .with_always_on_top()
        .with_taskbar(false);
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("desktop_lyrics_options"),
        builder,
        |ui, _| {
            if ui.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                bar.settings = false;
                return;
            }
            CentralPanel::default().show_inside(ui, |ui| {
                let s = &mut bar.prefs;
                ui.spacing_mut().item_spacing.y = 10.;
                Grid::new("lyric_style").spacing([14., 12.]).show(ui, |ui| {
                    ui.label(tr("歌词模式"));
                    let mut mode = String::from(if s.marquee { "marquee" } else { "center" });
                    if crate::theme::small_selector(
                        ui,
                        &mut mode,
                        [("marquee", "左右滚动"), ("center", "上下滚动")],
                    ) {
                        s.marquee = mode == "marquee";
                    }
                    ui.end_row();
                    ui.label(tr("字号"));
                    ui.add(Slider::new(&mut s.font, 12.0..=68.0).integer());
                    ui.end_row();
                    ui.label(tr("文字颜色"));
                    compact_color(ui, &mut s.fg);
                    ui.end_row();
                    ui.label(tr("歌词不透明度"));
                    ui.add(Slider::new(&mut s.lyric_opacity, 0..=100).suffix("%"));
                    ui.end_row();
                    ui.label(tr("背景色"));
                    compact_color(ui, &mut s.bg);
                    ui.end_row();
                    ui.label(tr("背景不透明度"));
                    // Keep the original transparency value on disk for existing profiles.
                    let mut opacity = 100 - s.transparency;
                    if ui
                        .add(Slider::new(&mut opacity, 0..=100).suffix("%"))
                        .changed()
                    {
                        s.transparency = 100 - opacity;
                    }
                    ui.end_row();
                    ui.label(tr("描边"));
                    crate::theme::small_toggle_switch(ui, "", &mut s.outline)
                        .on_hover_text(tr("描边"));
                    ui.end_row();
                    ui.label(tr("描边颜色"));
                    ui.add_enabled_ui(s.outline, |ui| compact_color(ui, &mut s.border));
                    ui.end_row();
                    #[cfg(windows)]
                    {
                        ui.label(tr("鼠标穿透"));
                        crate::theme::small_toggle_switch(ui, "", &mut s.passthrough)
                            .on_hover_text(tr("鼠标穿透"));
                        ui.end_row();
                    }
                });
                footer(ui, bar, player.as_deref_mut(), transport, exit);
            });
        },
    );
}

pub(crate) fn recover_displays(ctx:&Context) {
    if owner(ctx).is_none(){return;}
    if let Some(mut bar)=ctx.data(|d|d.get_temp::<Bar>(state_id())) {
        check_displays(ctx,&mut bar);
        ctx.data_mut(|d|d.insert_temp(state_id(),bar));
    }
}
fn check_displays(ctx:&Context,bar:&mut Bar) {
    // Check topology outside the child callback: a window left on a disconnected
    // monitor may stop providing usable geometry or draw callbacks.
    if bar.display_checked.elapsed()>=Duration::from_secs(1) {
        bar.display_checked=std::time::Instant::now();
        let areas=crate::screen_record::desktop_work_areas();
        if !areas.is_empty() && areas!=bar.display_areas {
            bar.display_areas=areas;
            let saved=Rect::from_min_size(
                bar.prefs.position.map(Pos2::from).unwrap_or(bar.initial_bounds.min),
                Vec2::from(bar.prefs.size));
            if let Some(fitted)=crate::native_window::fit_desktop_lyrics(saved,ctx.pixels_per_point()){
                bar.initial_bounds=fitted;
                bar.prefs.position=Some(fitted.min.into());
                bar.prefs.size=fitted.size().into();
                bar.drag_anchor=None;
                let id=ViewportId::from_hash_of("desktop_lyrics_bar");
                ctx.send_viewport_cmd_to(id,ViewportCommand::OuterPosition(fitted.min));
                ctx.send_viewport_cmd_to(id,ViewportCommand::InnerSize(fitted.size()));
                ctx.send_viewport_cmd_to(id,ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd_to(id,ViewportCommand::Visible(true));
                ctx.request_repaint_of(id);
            }
        }
    }
}
pub(crate) fn show(
    ctx: &Context,
    mut preview: Option<&mut Preview>,
    title: &str,
    transport: &mut Transport,
) {
    let mut bar = ctx
        .data(|d| d.get_temp::<Bar>(state_id()))
        .unwrap_or_else(|| {
            let mut prefs: StylePrefs = file()
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let screen = ctx
                .input(|i| i.viewport().monitor_size)
                .unwrap_or(vec2(1280., 720.));
            let w = if prefs.size[0] > 0. {
                prefs.size[0]
            } else {
                screen.x * 0.92
            };
            prefs.size = [w.max(280.), prefs.size[1].max(40.)];
            prefs.transparency = prefs.transparency.min(100);
            prefs.lyric_opacity = prefs.lyric_opacity.min(100);
            prefs.font = prefs.font.clamp(12., 68.);
            let position = pos2(
                (screen.x - prefs.size[0]) * 0.5,
                (screen.y - prefs.size[1] - 76.).max(0.),
            );
            let saved = Rect::from_min_size(
                prefs.position.map(Pos2::from).unwrap_or(position),
                Vec2::from(prefs.size),
            );
            let restored = crate::native_window::fit_desktop_lyrics(saved, ctx.pixels_per_point())
                .unwrap_or(saved);
            Bar {
                #[cfg(windows)]
                passing: false,
                #[cfg(windows)]
                alpha_pending: false,
                #[cfg(windows)]
                border_configured: false,
                prefs,
                initial_bounds: restored,
                settings: false,
                volume_hover: None,
                drag_anchor: None,
                saved_prefs: None,
                bounds_checked: std::time::Instant::now(),
                display_areas: crate::screen_record::desktop_work_areas(),
                display_checked: std::time::Instant::now(),
            }
        });
    check_displays(ctx,&mut bar);
    let playing = preview.as_deref().is_some_and(|p| p.is_playing());
    let loading = preview.as_deref().is_some_and(Preview::transport_loading);
    let lines = if let Some(player) = preview.as_deref_mut() {
        let position = player.position_now();
        player.lyrics.desktop_lines(position, title)
    } else {
        DesktopLines::single(format!("{} · {}", title, tr("无歌词")))
    };
    let mut exit = false;
    let title = format!("{} · {}", tr("桌面歌词"), std::process::id());
    let builder = ViewportBuilder::default()
        .with_title(&title)
        .with_inner_size(bar.initial_bounds.size())
        .with_position(bar.initial_bounds.min)
        .with_min_inner_size([280., 40.])
        .with_decorations(false)
        .with_has_shadow(false)
        .with_transparent(true)
        .with_taskbar(false)
        .with_active(false)
        .with_resizable(true)
        .with_always_on_top();
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("desktop_lyrics_bar"),
        builder,
        |ui, _| {
            if ui.input(|i| i.viewport().close_requested()) {
                exit = true;
                return;
            }
            #[cfg(windows)]
            if !bar.border_configured || bar.alpha_pending {
                bar.border_configured = configure_system_frame(&title, bar.alpha_pending);
                bar.alpha_pending = !bar.border_configured && bar.passing;
            }
            let r = ui
                .max_rect()
                .intersect(ui.clip_rect())
                .intersect(ui.ctx().content_rect());
            if let Some((pos, sz)) = ui.input(|i| {
                let v = i.viewport();
                if v.minimized == Some(true) {
                    return None;
                }
                Some((v.outer_rect?.min, v.inner_rect?.size()))
            }) && sz.x >= 280.
                && sz.y >= 40.
            {
                bar.prefs.position = Some([pos.x, pos.y]);
                bar.prefs.size = [sz.x, sz.y];
                // Re-check when displays disappear while the bar stays open.
                // Never constrain a live drag or continuously restore saved bounds.
                if bar.bounds_checked.elapsed() >= Duration::from_secs(1)
                    && bar.drag_anchor.is_none() && !ui.input(|i|i.pointer.any_down())
                {
                    bar.bounds_checked=std::time::Instant::now();
                    let current=Rect::from_min_size(pos,sz);
                    if let Some(fitted)=crate::native_window::fit_desktop_lyrics(current,ui.ctx().pixels_per_point()) {
                        if fitted.min.distance(current.min)>1. {
                            ui.ctx().send_viewport_cmd(ViewportCommand::OuterPosition(fitted.min));
                        }
                        if (fitted.size()-current.size()).length()>1. {
                            ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(fitted.size()));
                        }
                    }
                }
            }
            let style = &bar.prefs;
            let [red, g, b] = style.bg;
            ui.painter().rect_filled(
                r,
                7.,
                Color32::from_rgba_unmultiplied(
                    red,
                    g,
                    b,
                    ((100 - style.transparency) as f32 * 2.55).round() as u8,
                ),
            );
            let menu = Rect::from_min_size(r.min+vec2(8.,8.), vec2(28.,28.));
            let locked = cfg!(windows) && style.passthrough;
            #[cfg(windows)]
            {
                // The OS stops delivering pointer events while the bar is transparent to input.
                let holding_menu = ui.ctx().data(|d| d.get_temp::<bool>(ui.id().with("menu_dragging"))).unwrap_or(false);
                let pass = locked && !holding_menu
                    && floating::native_cursor(ui.ctx()).is_some_and(|p| !menu.contains(p));
                if pass != bar.passing {
                    ui.ctx()
                        .send_viewport_cmd(ViewportCommand::MousePassthrough(pass));
                    bar.passing = pass;
                    bar.alpha_pending = pass;
                    ui.ctx().request_repaint_of(ViewportId::ROOT);
                }
                if locked {
                    ui.ctx().request_repaint_after(Duration::from_millis(16));
                }
            }
            let response = if locked {
                ui.interact(menu, ui.id().with("menu_only"), Sense::click_and_drag())
            } else {
                ui.interact(r.shrink(6.), ui.id().with("drag"), Sense::click_and_drag())
            };
            ui.ctx().data_mut(|d| d.insert_temp(ui.id().with("menu_dragging"),
                response.is_pointer_button_down_on() || response.dragged()));
            // Anchor to screen coordinates. Window-local deltas change when the
            // window itself moves and would feed back into subsequent movements.
            let screen_pointer = floating::native_cursor(ui.ctx()).and_then(|p|
                ui.input(|i|i.viewport().inner_rect.map(|bounds|bounds.min+p.to_vec2())));
            if response.drag_started() {
                bar.drag_anchor = screen_pointer.zip(ui.input(|i|i.viewport().outer_rect.map(|r|r.min)));
            }
            if response.dragged() && let Some((start,origin))=bar.drag_anchor
                && let Some(pointer)=screen_pointer {
                let target=origin+(pointer-start);
                let size=ui.input(|i|i.viewport().inner_rect.map(|r|r.size())).unwrap_or(Vec2::from(bar.prefs.size));
                let proposed=Rect::from_min_size(target,size);
                let fitted=crate::native_window::fit_desktop_lyrics(proposed,ui.ctx().pixels_per_point()).unwrap_or(proposed);
                ui.ctx().send_viewport_cmd(ViewportCommand::OuterPosition(fitted.min));
                if (fitted.size()-size).length()>1. {
                    ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(fitted.size()));
                }
                ui.ctx().request_repaint_after(Duration::from_millis(16));
            }
            if !ui.input(|i|i.pointer.primary_down()) {
                bar.drag_anchor=None;
            }
            if response.secondary_clicked()
                || response.clicked()
                    && response
                        .interact_pointer_pos()
                        .is_some_and(|p| menu.contains(p))
            {
                bar.settings = !bar.settings;
            }
            if ui.rect_contains_pointer(menu) {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter()
                    .rect_filled(menu, 5., Color32::from_black_alpha(90));
            }
            if loading {
                floating::loading_ring(ui, menu);
            }
            floating::menu_icon(ui, menu.shrink(8.), Color32::WHITE);
            paint_lines(ui, r.shrink2(vec2(40., 0.)), &lines, style);
            if !locked && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| r.contains(p))) {
                ui.painter().rect_stroke(
                    r.shrink(1.5),
                    6.,
                    Stroke::new(1.25, Color32::from_white_alpha(180)),
                    StrokeKind::Inside,
                );
            }
            if !locked {
                floating::resize_edges(ui.ctx(), r);
            }
        },
    );
    let sliding = lines.slide_remaining > 0.;
    if bar.settings && !exit {
        options(ctx, &mut bar, &mut exit, preview, transport);
    }
    if bar.saved_prefs.as_ref()!=Some(&bar.prefs) && bar.drag_anchor.is_none()
        && !ctx.input(|i|i.pointer.primary_down()) {
        if let Some(path) = file()
            && let Some(parent) = path.parent()
            && let Ok(data) = serde_json::to_vec(&bar.prefs)
        {
            let _ = std::fs::create_dir_all(parent);
            if std::fs::write(path, data).is_ok() {
                bar.saved_prefs=Some(bar.prefs.clone());
            }
        }
        ctx.request_repaint();
    }
    let animate = playing && sliding;
    ctx.data_mut(|d| d.insert_temp(state_id(), bar));
    if exit {
        close(ctx);
    } else {
        ctx.request_repaint_after(Duration::from_millis(if animate { 16 } else { 100 }));
    }
}
