//! Shared native dialog host. Embedded backends retain the original egui window.
use eframe::egui;

#[derive(Clone, Copy)]
struct MainBounds {
    physical_rect: egui::Rect,
    work_area: Option<egui::Rect>,
}

/// Save the root window's OS bounds before any nested dialog changes the current viewport.
pub fn track_main_window(ctx: &egui::Context) {
    if ctx.viewport_id() != egui::ViewportId::ROOT {
        return;
    }
    if let Some(rect) =
        ctx.input(|input| input.viewport().outer_rect.or(input.viewport().inner_rect))
    {
        let scale = ctx.pixels_per_point();
        let physical_rect = egui::Rect::from_min_max(
            (rect.min.to_vec2() * scale).to_pos2(),
            (rect.max.to_vec2() * scale).to_pos2(),
        );
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("native_dialog_main_bounds"),
                MainBounds {
                    physical_rect,
                    work_area: monitor_work_area(physical_rect),
                },
            )
        });
    }
}

fn centered_position(parent: egui::Rect, outer_size: egui::Vec2, scale: f32) -> Option<egui::Pos2> {
    if !parent.is_finite()
        || !outer_size.is_finite()
        || !scale.is_finite()
        || scale <= 0.0
        || parent.width() <= 0.0
        || parent.height() <= 0.0
    {
        return None;
    }
    // Physical monitor coordinates also handle negative monitor origins and different DPI scales.
    Some((parent.center().to_vec2() / scale - outer_size * 0.5).to_pos2())
}

/// Center on the parent first; then shrink oversized windows and correct only overflow.
fn fitted_bounds(
    parent: egui::Rect,
    inner: egui::Vec2,
    decoration: egui::Vec2,
    work: egui::Rect,
    scale: f32,
) -> Option<(egui::Pos2, egui::Vec2)> {
    let centered = centered_position(parent, inner + decoration, scale)?;
    if !work.is_finite()
        || work.width() <= 0.
        || work.height() <= 0.
        || !inner.is_finite()
        || !decoration.is_finite()
    {
        return None;
    }
    let min = (work.min.to_vec2() / scale).to_pos2();
    let max = (work.max.to_vec2() / scale).to_pos2();
    let available = (max - min - decoration).max(egui::vec2(1., 1.));
    let fitted = inner.min(available).max(egui::vec2(1., 1.));
    let outer = fitted + decoration;
    let centered = if fitted != inner {
        centered_position(parent, outer, scale)?
    } else {
        centered
    };
    let limit = (max - outer).max(min);
    Some((
        egui::pos2(
            centered.x.clamp(min.x, limit.x),
            centered.y.clamp(min.y, limit.y),
        ),
        fitted,
    ))
}

pub(crate) fn restore_borderless(rect: egui::Rect, scale: f32) -> Option<egui::Rect> {
    let physical = egui::Rect::from_min_size((rect.min.to_vec2()*scale).to_pos2(),rect.size()*scale);
    let work = monitor_work_area(physical)?;
    let (pos,size) = fitted_bounds(physical,rect.size(),egui::Vec2::ZERO,work,scale)?;
    Some(egui::Rect::from_min_size(pos,size))
}

pub(crate) fn fit_desktop_lyrics(rect: egui::Rect, scale:f32)->Option<egui::Rect>{
    if !rect.is_finite() || !scale.is_finite() || scale<=0. {return None;}
    let physical=egui::Rect::from_min_size((rect.min.to_vec2()*scale).to_pos2(),rect.size()*scale);
    let areas=crate::screen_record::desktop_work_areas();
    let desktop=areas.iter().copied().reduce(|a,b|a.union(b))?;
    // A spanning window may use the combined desktop. A window wholly inside a
    // disconnected gap or on a removed display goes to the nearest real monitor.
    let work=if areas.iter().any(|a|a.intersects(physical)){desktop}else{monitor_work_area(physical)?};
    let (pos,size)=fitted_bounds(physical,rect.size(),egui::Vec2::ZERO,work,scale)?;
    Some(egui::Rect::from_min_size(pos,size))
}

#[cfg(windows)]
fn monitor_work_area(rect: egui::Rect) -> Option<egui::Rect> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct Info {
        size: u32,
        monitor: Rect,
        work: Rect,
        flags: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromRect(rect: *const Rect, flags: u32) -> *mut c_void;
        fn GetMonitorInfoW(monitor: *mut c_void, info: *mut c_void) -> i32;
    }
    if !rect.is_finite() {
        return None;
    }
    let center = rect.center();
    let rect = Rect {
        left: center.x.floor() as i32,
        top: center.y.floor() as i32,
        right: center.x.floor() as i32 + 1,
        bottom: center.y.floor() as i32 + 1,
    };
    let mut info = Info {
        size: std::mem::size_of::<Info>() as u32,
        monitor: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        work: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        flags: 0,
    };
    unsafe {
        let monitor = MonitorFromRect(&rect, 2);
        if monitor.is_null() || GetMonitorInfoW(monitor, (&mut info as *mut Info).cast()) == 0 {
            return None;
        }
    }
    let work = egui::Rect::from_min_max(
        egui::pos2(info.work.left as f32, info.work.top as f32),
        egui::pos2(info.work.right as f32, info.work.bottom as f32),
    );
    (work.width() > 0. && work.height() > 0.).then_some(work)
}
#[cfg(not(windows))]
fn monitor_work_area(_: egui::Rect) -> Option<egui::Rect> {
    None
}

#[derive(Clone, Default)]
struct Placement {
    initialized: bool,
    pending: bool,
    attempts: u8,
    stable: u8,
    last_size: Option<egui::Vec2>,
    closed: bool,
    decoration: Option<egui::Vec2>,
    initial_inner: Option<egui::Vec2>,
}

/// An explicit reopen action also restores an existing dialog's placement and focus.
pub fn wake(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|data| data.insert_temp(id.with("native_dialog_wake"), true));
    ctx.request_repaint();
}

pub struct Window<'a> {
    title: String,
    id: egui::Id,
    open: Option<&'a mut bool>,
    width: f32,
    height: f32,
    resizable: bool,
    minimum_width: Option<f32>,
    minimum_height: Option<f32>,
    maximum_width: Option<f32>,
    modal: bool,
    always_on_top: bool,
    fit_height: bool,
    solid_scroll: bool,
    scrollable: bool,
    retain_on_close_request: bool,
    block_close_request: bool,
}

impl<'a> Window<'a> {
    pub fn new(title: impl Into<String>) -> Self {
        let title = title.into();
        Self {
            id: egui::Id::new(&title),
            title,
            open: None,
            retain_on_close_request: false,
            block_close_request: false,
            width: 380.0,
            height: 480.0,
            resizable: true,
            minimum_width: None,
            minimum_height: None,
            maximum_width: None,
            modal: false,
            always_on_top: false,
            fit_height: false,
            solid_scroll: false,
            scrollable: true,
        }
    }
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = id;
        self
    }
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }
    pub fn default_width(mut self, width: f32) -> Self {
        self.width = width + 16.0;
        self
    }
    pub fn default_height(mut self, height: f32) -> Self {
        if height > 0.0 {
            self.height = height + 16.0;
        }
        self
    }
    pub fn min_width(mut self, width: f32) -> Self {
        self.minimum_width = Some(width + 16.0);
        self
    }
    pub fn min_height(mut self, height: f32) -> Self {
        self.minimum_height = Some(height + 16.0);
        self
    }
    pub fn max_width(mut self, width: f32) -> Self {
        self.maximum_width = Some(width + 16.0);
        self
    }
    pub fn resizable(mut self, value: bool) -> Self {
        self.resizable = value;
        self
    }
    pub fn solid_scroll(mut self) -> Self {
        self.solid_scroll = true;
        self
    }
    pub fn scrollable(mut self, value: bool) -> Self {
        self.scrollable = value;
        self
    }
    pub fn fit_height(mut self) -> Self {
        self.fit_height = true;
        self
    }
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }
    pub fn always_on_top(mut self) -> Self {
        self.always_on_top = true;
        self
    }
    // Native title bars are managed by the OS; fresh dialogs are centered on the main window.
    pub fn collapsible(self, _: bool) -> Self {
        self
    }
    pub fn title_bar(self, _: bool) -> Self {
        self
    }
    pub fn movable(self, _: bool) -> Self {
        self
    }
    pub fn anchor(self, _: egui::Align2, _: egui::Vec2) -> Self {
        self
    }
    pub fn fixed_size(mut self, size: egui::Vec2) -> Self {
        self.width = size.x + 16.0;
        self.height = size.y + 16.0;
        self.resizable = false;
        self
    }

    pub fn retain_on_close_request(mut self) -> Self {
        self.retain_on_close_request=true;
        self
    }

    pub fn block_close_request(mut self, block: bool) -> Self {
        self.block_close_request = block;
        self
    }

    pub fn show(mut self, ctx: &egui::Context, contents: impl FnOnce(&mut egui::Ui)) {
        if self.open.as_deref() == Some(&false) {
            return;
        }
        let viewport_id = egui::ViewportId(self.id);
        let state_id = self.id.with("native_dialog_placement");
        let main = ctx
            .data(|data| data.get_temp::<MainBounds>(egui::Id::new("native_dialog_main_bounds")));
        let mut placement = ctx
            .data_mut(|data| data.get_temp::<Placement>(state_id))
            .unwrap_or_default();
        let exists = ctx.input(|input| input.raw.viewports.contains_key(&viewport_id));
        let requested_wake = ctx
            .data_mut(|data| data.remove_temp::<bool>(self.id.with("native_dialog_wake")))
            .unwrap_or(false);
        // A live viewport can skip root passes while another window is drawing.
        // Only reopen for actual lifecycle changes or an explicit wake request.
        let fresh = requested_wake || placement.closed || !placement.initialized || !exists;
        if fresh {
            placement = Placement {
                pending: true,
                initialized: true,
                ..Default::default()
            };
        }
        if self.modal && !ctx.embed_viewports() {
            // Keep the parent's original input protection while the native confirmation is open.
            egui::Modal::new(self.id.with("parent_blocker"))
                .frame(egui::Frame::NONE)
                .show(ctx, |_| {});
        }
        let mut open = true;
        let mut contents = Some(contents);
        let estimated_decoration = placement.decoration.unwrap_or(egui::vec2(16., 48.));
        let initial = main.and_then(|main| {
            main.work_area.and_then(|work| {
                fitted_bounds(
                    main.physical_rect,
                    egui::vec2(self.width, self.height),
                    estimated_decoration,
                    work,
                    ctx.pixels_per_point(),
                )
            })
        });
        let initial_size = initial.map_or(egui::vec2(self.width, self.height), |(_, size)| size);
        let initial_size = *placement.initial_inner.get_or_insert(initial_size);
        let initial_max = main.and_then(|main| main.work_area).map(|work| {
            (work.size() / ctx.pixels_per_point() - estimated_decoration).max(egui::vec2(1., 1.))
        });
        let mut builder = egui::ViewportBuilder::default()
            .with_title(&self.title)
            .with_inner_size(initial_size)
            .with_resizable(self.resizable)
            .with_close_button(self.open.is_some())
            .with_icon(crate::application_icon());
        if self.always_on_top {
            builder = builder.with_window_level(egui::WindowLevel::AlwaysOnTop);
        }
        let minimum_inner = (self.minimum_width.is_some() || self.minimum_height.is_some()).then(|| {
            egui::vec2(self.minimum_width.unwrap_or(1.0), self.minimum_height.unwrap_or(120.0))
        });
        if let Some(minimum) = minimum_inner {
            builder = builder.with_min_inner_size(initial_max.map_or(minimum, |limit| minimum.min(limit)));
        }
        if let Some(width) = self.maximum_width {
            builder = builder.with_max_inner_size([width, f32::INFINITY]);
        }
        if fresh {
            if let Some(position) = initial.map(|(position, _)| position).or_else(|| {
                main.and_then(|main| {
                    centered_position(main.physical_rect, initial_size, ctx.pixels_per_point())
                })
            }) {
                builder = builder.with_position(position);
            }
        }
        ctx.show_viewport_immediate(viewport_id, builder, |viewport_ui, class| {
            let viewport_context=viewport_ui.ctx().clone();
            let child_ctx=&viewport_context;
            let Some(contents) = contents.take() else {
                return;
            };
            if class == egui::ViewportClass::EmbeddedWindow {
                let mut window = egui::Window::new(&self.title)
                    .id(self.id)
                    .default_width(self.width - 16.0)
                    .resizable(self.resizable);
                if let Some(height) = self.minimum_height {
                    window = window.min_height(height - 16.0);
                }
                if fresh {
                    window = window.current_pos(
                        child_ctx.content_rect().center()
                            - egui::vec2(self.width, self.height) * 0.5,
                    );
                }
                if self.open.is_some() {
                    window.open(&mut open).show(&mut *viewport_ui, contents);
                } else {
                    window.show(&mut *viewport_ui, contents);
                }
            } else {
                if fresh {
                    child_ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    child_ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    child_ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                if child_ctx.input(|input| input.viewport().close_requested()) {
                    if self.block_close_request || self.open.is_none() {
                        child_ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                    if !self.block_close_request {
                        open = false;
                    }
                }
                let mut target_inner = child_ctx.input(|input| input.content_rect().size());
                let mut resizing = false;
                let decoration = child_ctx.input(|input| {
                    input
                        .viewport()
                        .outer_rect
                        .zip(input.viewport().inner_rect)
                        .map(|(outer, inner)| (outer.size() - inner.size()).max(egui::Vec2::ZERO))
                });
                if let Some(decoration) = decoration {
                    placement.decoration = Some(decoration);
                }
                let maximum_inner = main.and_then(|main| main.work_area).map(|work| {
                    (work.size() / child_ctx.pixels_per_point()
                        - decoration.unwrap_or(estimated_decoration))
                    .max(egui::vec2(1., 1.))
                });
                crate::egui_compat::CentralPanel::default().show(&mut *viewport_ui, |ui| {
                    if self.solid_scroll {
                        ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                    }
                    let content_size = if self.scrollable {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, true])
                            .show(ui, contents)
                            .content_size
                    } else {
                        contents(ui);
                        ui.min_size()
                    };
                    if !self.resizable || self.fit_height {
                        let maximum_height = maximum_inner
                            .map(|size| size.y)
                            .or_else(|| {
                                child_ctx
                                    .input(|input| input.viewport().monitor_size)
                                    .map(|size| (size.y - 100.).max(120.))
                            })
                            .unwrap_or(800.0);
                        let minimum_height = self.minimum_height.unwrap_or(80.0).min(maximum_height);
                        let height = (content_size.y + 16.0).clamp(minimum_height, maximum_height);
                        let current_height = child_ctx.input(|input| input.content_rect().height());
                        if (current_height - height).abs() > 1.0 {
                            target_inner = egui::vec2(
                                if self.resizable {
                                    child_ctx.input(|input| input.content_rect().width())
                                } else {
                                    self.width
                                        .min(maximum_inner.map_or(f32::INFINITY, |size| size.x))
                                },
                                height,
                            );
                            resizing = true;
                            child_ctx
                                .send_viewport_cmd(egui::ViewportCommand::InnerSize(target_inner));
                        }
                    }
                });
                if placement.pending {
                    placement.attempts = placement.attempts.saturating_add(1);
                    if let Some((main, decoration)) = main.zip(decoration) {
                        if let Some(work) = main.work_area {
                            if let Some((_, size)) = fitted_bounds(
                                main.physical_rect,
                                target_inner,
                                decoration,
                                work,
                                child_ctx.pixels_per_point(),
                            ) {
                                let limit = (work.size() / child_ctx.pixels_per_point()
                                    - decoration)
                                    .max(egui::vec2(1., 1.));
                                if let Some(minimum) = minimum_inner {
                                    child_ctx.send_viewport_cmd(
                                        egui::ViewportCommand::MinInnerSize(minimum.min(limit)),
                                    );
                                }
                                child_ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(
                                    egui::vec2(
                                        self.maximum_width.unwrap_or(f32::INFINITY).min(limit.x),
                                        limit.y,
                                    ),
                                ));
                                if (size - target_inner).length() > 1. {
                                    target_inner = size;
                                    resizing = true;
                                    child_ctx
                                        .send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                                }
                            }
                        }
                        let outer_size = target_inner + decoration;
                        let position = main
                            .work_area
                            .and_then(|work| {
                                fitted_bounds(
                                    main.physical_rect,
                                    target_inner,
                                    decoration,
                                    work,
                                    child_ctx.pixels_per_point(),
                                )
                                .map(|(position, _)| position)
                            })
                            .or_else(|| {
                                centered_position(
                                    main.physical_rect,
                                    outer_size,
                                    child_ctx.pixels_per_point(),
                                )
                            });
                        if let Some(position) = position {
                            let current = child_ctx.input(|input| input.viewport().outer_rect.map(|rect| rect.min));
                            if current.is_none_or(|current| (current - position).length() > 1.0) {
                                child_ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(position));
                            }
                        }
                        placement.stable = if !resizing
                            && placement
                                .last_size
                                .is_some_and(|last| (last - outer_size).length() < 1.0)
                        {
                            placement.stable.saturating_add(1)
                        } else {
                            0
                        };
                        placement.last_size = Some(outer_size);
                    }
                    // Stop positioning once the actual outer frame and fitted height have settled.
                    // Later dragging, resizing or changes to content do not lock the window in place.
                    if placement.stable >= 2 || placement.attempts >= 12 {
                        placement.pending = false;
                    } else {
                        child_ctx.request_repaint();
                    }
                }
            }
        });
        placement.closed = !open && !self.retain_on_close_request;
        ctx.data_mut(|data| data.insert_temp(state_id, placement));
        if let Some(value) = self.open.as_mut() {
            **value = open;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_viewports_reuse_the_same_icon_identity() {
        assert!(std::sync::Arc::ptr_eq(&crate::application_icon(), &crate::application_icon()));
    }

    #[test]
    fn first_centers_on_parent_then_corrects_only_overflow() {
        let work = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920., 1040.));
        let inner = egui::vec2(800., 600.);
        let chrome = egui::vec2(16., 40.);
        for (parent, expected) in [
            (
                egui::Rect::from_min_size(egui::pos2(600., 300.), egui::vec2(600., 400.)),
                egui::pos2(492., 180.),
            ),
            (
                egui::Rect::from_min_size(egui::pos2(1800., 900.), egui::vec2(100., 100.)),
                egui::pos2(1104., 400.),
            ),
            (
                egui::Rect::from_min_size(egui::pos2(-200., -100.), egui::vec2(100., 100.)),
                egui::Pos2::ZERO,
            ),
        ] {
            let (position, size) = fitted_bounds(parent, inner, chrome, work, 1.).unwrap();
            assert_eq!(position, expected);
            assert_eq!(size, inner);
            assert!(work.contains_rect(egui::Rect::from_min_size(position, size + chrome)));
        }
    }
    #[test]
    fn oversized_dialogs_fit_negative_monitor_work_area_at_multiple_dpi_scales() {
        let work = egui::Rect::from_min_max(egui::pos2(-1872., 36.), egui::pos2(0., 1040.));
        let parent = egui::Rect::from_min_size(egui::pos2(-1000., 800.), egui::vec2(1200., 600.));
        for scale in [1., 1.25, 1.5, 2.] {
            let chrome = egui::vec2(16., 40.);
            let (position, inner) =
                fitted_bounds(parent, egui::vec2(2400., 1800.), chrome, work, scale).unwrap();
            let outer = egui::Rect::from_min_size(
                (position.to_vec2() * scale).to_pos2(),
                (inner + chrome) * scale,
            );
            assert!(work.expand(0.01).contains_rect(outer));
            assert!(inner.x > 0. && inner.y > 0.);
        }
        assert!(
            fitted_bounds(parent, egui::vec2(100., 100.), egui::Vec2::ZERO, work, 0.).is_none()
        );
    }
    #[test]
    fn aligns_outer_centers_with_negative_monitor_coordinates_and_dpi() {
        let parent =
            egui::Rect::from_min_size(egui::pos2(-1600.0, 100.0), egui::vec2(1200.0, 900.0));
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let outer = egui::vec2(400.0, 600.0);
            let position = centered_position(parent, outer, scale).unwrap();
            assert!(
                ((position.to_vec2() + outer * 0.5) * scale - parent.center().to_vec2()).length()
                    < 0.01
            );
        }
        assert!(centered_position(parent, egui::vec2(400.0, 600.0), 0.0).is_none());
    }
    #[test]
    fn fitted_height_keeps_the_same_center() {
        let parent = egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::vec2(800.0, 600.0));
        let initial = centered_position(parent, egui::vec2(380.0, 560.0), 1.0).unwrap();
        let fitted = centered_position(parent, egui::vec2(380.0, 700.0), 1.0).unwrap();
        assert_eq!(initial.x, fitted.x);
        assert_eq!(initial.y - fitted.y, 70.0);
    }
}

/// OS file dragging can suppress winit cursor events or send PointerGone.
/// Query client coordinates from the real root HWND instead of a stale egui pointer.
pub(crate) fn track_file_drop(ctx: &egui::Context, frame: &eframe::Frame) {
    let dragging = ctx
        .input(|input| !input.raw.hovered_files.is_empty() || !input.raw.dropped_files.is_empty());
    let id = egui::Id::new("native_file_drop_position");
    let position = if dragging {
        file_drop_cursor(ctx, frame)
    } else {
        None
    };
    ctx.data_mut(|data| {
        if let Some(position) = position {
            data.insert_temp(id, position);
        } else {
            data.remove::<egui::Pos2>(id);
        }
    });
    if dragging {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

pub(crate) fn file_drop_position(ctx: &egui::Context) -> Option<egui::Pos2> {
    if ctx.viewport_id()!=egui::ViewportId::ROOT { return current_viewport_drop_cursor(ctx); }
    ctx.data(|data| data.get_temp(egui::Id::new("native_file_drop_position")))
}

// A native child viewport has its own client origin; root HWND coordinates cannot be reused.
#[cfg(windows)]
fn current_viewport_drop_cursor(ctx:&egui::Context)->Option<egui::Pos2> {
    if !ctx.input(|i|!i.raw.hovered_files.is_empty()||!i.raw.dropped_files.is_empty()) { return None; }
    #[repr(C)] struct Point {x:i32,y:i32}
    #[link(name="user32")] unsafe extern "system" {fn GetCursorPos(point:*mut Point)->i32;}
    let mut point=Point{x:0,y:0};
    if unsafe{GetCursorPos(&mut point)}==0 {return None;}
    let inner=ctx.input(|i|i.viewport().inner_rect)?;
    viewport_drop_point([point.x,point.y],inner,ctx.pixels_per_point())
}
#[cfg(not(windows))]
fn current_viewport_drop_cursor(ctx:&egui::Context)->Option<egui::Pos2> {ctx.input(|i|i.pointer.latest_pos())}
#[cfg(any(windows,test))]
fn viewport_drop_point(screen:[i32;2],inner:egui::Rect,scale:f32)->Option<egui::Pos2> {
    if !scale.is_finite()||scale<=0.||!inner.is_finite()||!inner.is_positive() {return None;}
    let point=egui::pos2(screen[0] as f32/scale,screen[1] as f32/scale);
    if !inner.contains(point)||point.x>=inner.right()||point.y>=inner.bottom() {return None;}
    Some((point-inner.min).to_pos2())
}

#[cfg(windows)]
fn file_drop_cursor(ctx: &egui::Context, frame: &eframe::Frame) -> Option<egui::Pos2> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct ClientRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
        fn ScreenToClient(window: *mut c_void, point: *mut Point) -> i32;
        fn GetClientRect(window: *mut c_void, rect: *mut ClientRect) -> i32;
    }
    let RawWindowHandle::Win32(window) = frame.window_handle().ok()?.as_raw() else {
        return None;
    };
    let hwnd = window.hwnd.get() as *mut c_void;
    let mut point = Point { x: 0, y: 0 };
    let mut rect = ClientRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        if GetCursorPos(&mut point) == 0
            || ScreenToClient(hwnd, &mut point) == 0
            || GetClientRect(hwnd, &mut rect) == 0
        {
            return None;
        }
    }
    client_drop_point(
        [point.x, point.y],
        [rect.right, rect.bottom],
        ctx.pixels_per_point(),
    )
}

#[cfg(any(windows, test))]
fn client_drop_point(point: [i32; 2], size: [i32; 2], scale: f32) -> Option<egui::Pos2> {
    if !scale.is_finite()
        || scale <= 0.
        || point[0] < 0
        || point[1] < 0
        || point[0] >= size[0]
        || point[1] >= size[1]
    {
        return None;
    }
    Some(egui::pos2(point[0] as f32 / scale, point[1] as f32 / scale))
}

#[cfg(not(windows))]
fn file_drop_cursor(ctx: &egui::Context, _frame: &eframe::Frame) -> Option<egui::Pos2> {
    ctx.input(|input| input.pointer.latest_pos())
}

#[cfg(test)]
mod file_drop_tests {
    #[test]
    fn child_viewport_drop_position_uses_its_own_origin_and_scale() {
        let child=eframe::egui::Rect::from_min_size(eframe::egui::pos2(-800.,100.),eframe::egui::vec2(600.,400.));
        assert_eq!(super::viewport_drop_point([-900,300],child,1.5),Some(eframe::egui::pos2(200.,100.)));
        assert!(super::viewport_drop_point([300,300],child,1.5).is_none());
        assert!(super::viewport_drop_point([-300,300],child,1.5).is_none());
        assert!(super::viewport_drop_point([-900,300],child,0.).is_none());
        assert!(super::viewport_drop_point([-900,300],child,f32::NAN).is_none());
    }
    #[test]
    fn client_pixels_convert_at_display_and_ui_scale_without_accepting_outside() {
        assert_eq!(
            super::client_drop_point([450, 300], [1200, 900], 1.5),
            Some(eframe::egui::pos2(300., 200.))
        );
        for point in [[-1, 30], [30, -1], [1200, 30], [30, 900]] {
            assert!(super::client_drop_point(point, [1200, 900], 1.5).is_none());
        }
        assert!(super::client_drop_point([20, 20], [100, 100], 0.).is_none());
    }
}
