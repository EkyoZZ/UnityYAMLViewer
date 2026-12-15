use eframe::egui::{self, Color32, RichText, Stroke};

pub(crate) const BLUE: Color32 = Color32::from_rgb(0, 127, 255);
pub(crate) const UNITY_PREVIEW_BACKGROUND: [u8;3] = [0x22,0x3b,0x54];

/// Clear a search/filter field without submitting it or losing keyboard focus.
pub(crate) fn clear_icon(ui:&mut egui::Ui,rect:egui::Rect)->egui::Response{
    let response=ui.interact(rect,ui.id().with(("clear_search",rect.min.x.to_bits(),rect.min.y.to_bits())),egui::Sense::click());
    crate::icons::paint(ui,crate::icons::Icon::Close,rect.shrink(rect.width()*0.21),ui.visuals().text_color());
    response.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,response.enabled(),crate::localization::tr("清除查找")));
    response
}
pub(crate) fn clear_text_button(ui:&mut egui::Ui,response:&mut egui::Response,text:&mut String){
    let side=response.rect.height().min(22.0);
    let rect=egui::Rect::from_center_size(egui::pos2(response.rect.right()-side*0.5-2.0,response.rect.center().y),egui::vec2(side,side));
    let clear=clear_icon(ui,rect);
    if clear.on_hover_text(crate::localization::tr("清除查找")).clicked(){text.clear();response.mark_changed();response.request_focus();}
}
pub(crate) fn clearable_text(ui:&mut egui::Ui,text:&mut String,hint:&str,width:f32)->egui::Response{
    let height=ui.spacing().interact_size.y;
    let mut response=ui.add_sized([width,height],egui::TextEdit::singleline(text).vertical_align(egui::Align::Center).hint_text(hint).desired_width(width)
        .margin(egui::Margin{left:4,right:26,top:2,bottom:2}));
    clear_text_button(ui,&mut response,text);response
}

pub(crate) fn menu_no_wrap(ui: &mut egui::Ui) {
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
}

// Separate styles let System preference retain egui's live OS theme detection.
pub fn install(ctx: &egui::Context) {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let dark = theme == egui::Theme::Dark;
            let (panel, surface, input, border, text, selected, hover) = if dark {
                (rgb(46,48,61), rgb(38,40,51), rgb(35,37,47), rgb(69,71,83), rgb(245,246,250), rgb(33,78,129), rgb(52,56,70))
            } else {
                (rgb(245,245,245), Color32::WHITE, Color32::WHITE, rgb(211,214,220), rgb(24,26,31), rgb(207,227,249), rgb(231,240,251))
            };
            let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
            // Keep the pre-upgrade coverage curve without changing faces or sizes.
            visuals.text_options.color_transfer_function=egui::epaint::FontColorTransferFunction::Gamma(0.55);
            visuals.text_options.font_hinting=false;
            visuals.text_options.subpixel_binning=false;
            visuals.panel_fill = panel;
            visuals.window_fill = surface;
            visuals.extreme_bg_color = input;
            visuals.faint_bg_color = if dark { rgb(42,44,56) } else { rgb(237,237,237) };
            visuals.override_text_color = Some(text);
            visuals.hyperlink_color = BLUE;
            visuals.selection.bg_fill = selected;
            visuals.selection.stroke = Stroke::new(1.0_f32, if dark { Color32::WHITE } else { text });
            visuals.window_stroke = Stroke::new(1.0_f32, border);
            visuals.window_corner_radius = egui::CornerRadius::same(8);
            for widget in [&mut visuals.widgets.noninteractive, &mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active, &mut visuals.widgets.open] {
                widget.bg_fill = surface;
                widget.weak_bg_fill = surface;
                widget.bg_stroke = Stroke::new(1.0_f32, border);
                widget.fg_stroke = Stroke::new(1.0_f32, text);
                widget.corner_radius = egui::CornerRadius::same(4);
            }
            visuals.widgets.noninteractive.bg_fill = panel;
            visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text);
            visuals.widgets.hovered.bg_fill = hover;
            visuals.widgets.hovered.weak_bg_fill = hover;
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BLUE);
            visuals.widgets.active.bg_fill = selected;
            visuals.widgets.active.weak_bg_fill = selected;
            visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, BLUE);
            visuals.widgets.open.bg_fill = selected;
            visuals.widgets.open.weak_bg_fill = selected;
            style.visuals = visuals;
        });
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 { Color32::from_rgb(r,g,b) }

/// Shared appearance for all standard sliders, including read-only property ranges.
/// Scoped styling avoids changing nearby buttons, inputs or custom color gradients.
pub fn slider(ui: &mut egui::Ui, enabled: bool, slider: egui::Slider<'_>) -> egui::Response {
    ui.scope(|ui| {
        let dark = ui.visuals().dark_mode;
        ui.spacing_mut().slider_rail_height = 5.0;
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.bg_fill = if dark { rgb(112,122,142) } else { rgb(161,175,194) };
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.5_f32, if dark { rgb(126,190,255) } else { rgb(0,91,190) });
        visuals.widgets.noninteractive.bg_fill = if dark { rgb(160,177,202) } else { rgb(86,108,139) };
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.5_f32, if dark { rgb(214,229,250) } else { rgb(39,63,96) });
        visuals.widgets.hovered.bg_fill = BLUE;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
        visuals.widgets.active.bg_fill = BLUE;
        visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
        visuals.selection.bg_fill = BLUE;
        ui.add_enabled(enabled, slider.trailing_fill(true))
    }).inner
}

pub fn zoom_slider(ui: &mut egui::Ui, value: &mut f32, maximum: f32) -> egui::Response {
    slider(ui, true, egui::Slider::new(value,1.0..=maximum).logarithmic(true).suffix("×"))
}

pub fn set_preference(ctx: &egui::Context, preference: &str) {
    ctx.set_theme(match preference {
        "light" => egui::ThemePreference::Light,
        "dark" => egui::ThemePreference::Dark,
        _ => egui::ThemePreference::System,
    });
}

/// Joined tabs with a solid blue active segment, matching the reference.
pub fn selector(ui: &mut egui::Ui, preference: &mut String) {
    selector_inner(ui, preference, false, [("light", "浅色"), ("dark", "深色"), ("system", "系统")]);
}
pub fn hierarchy_depth_selector(ui: &mut egui::Ui, preference: &mut String) {
    selector_inner(ui, preference, false, [("1", "1"), ("2", "2"), ("3", "3"), ("all", "全部")]);
}
pub fn video_decoder_selector(ui:&mut egui::Ui,preference:&mut String) {
    selector_inner(ui,preference,true,[("auto","自动"),("none","软解"),("d3d11va","硬解")]);
}
pub fn video_scale_selector(ui:&mut egui::Ui,preference:&mut String) {
    selector_inner(ui,preference,true,[("fit","适应窗口"),("native","原尺寸"),("free","自由缩放")]);
}
pub fn video_scale_selector_with_alpha(ui:&mut egui::Ui,preference:&mut String,alpha:u8){
    selector_inner_sized(ui,preference,SelectorSize::Compact,[("fit","适应窗口"),("native","原尺寸"),("free","自由缩放")],1.0,Some(alpha));
}

pub fn toolbar_selector(ui: &mut egui::Ui, preference: &mut String) {
    selector_inner(ui, preference, true, [("light", "浅色"), ("dark", "深色"), ("system", "系统")]);
}

/// Compact joined segments, sharing the toolbar theme selector's implementation.
pub fn compact_selector<const N:usize>(ui:&mut egui::Ui,value:&mut String,labels:[(&str,&str);N])->bool {
    let previous=value.clone();selector_inner(ui,value,true,labels);*value!=previous
}

/// Small variant of the shared joined tabs, used in timelines and preview controls.
pub fn small_selector<const N: usize>(ui: &mut egui::Ui, value: &mut String, labels: [(&str, &str); N]) -> bool {
    let previous = value.clone();
    selector_inner_sized(ui, value, SelectorSize::Small, labels, 1.0,None);
    *value != previous
}


pub(crate) fn size_link(ui: &mut egui::Ui, linked: &mut bool) -> bool {
    use crate::localization::tr;
    let width = ui.spacing().icon_width + ui.spacing().icon_spacing;
    let button = ui.add_sized([width,52.0],egui::Button::new("").frame(false));
    let clicked = button.clicked();
    if clicked { *linked = !*linked; }
    let tint = if *linked { BLUE } else { egui::Color32::from_gray(128) };
    egui::Image::new(egui::include_image!("../assets/icons/size-link.svg")).tint(tint).paint_at(ui,button.rect);
    button.widget_info(||egui::WidgetInfo::labeled(egui::Role::CheckBox,button.enabled(),tr("锁定宽高比例")));
    button.on_hover_text(tr("锁定宽高比例；重新锁定时以宽度为准恢复比例。"));
    clicked
}

pub(crate) fn image_scale_selector(ui: &mut egui::Ui, fit: &mut bool) -> bool {
    let mut mode = if *fit { "fit" } else { "native" }.to_owned();
    let clicked = selector_inner_scaled(ui, &mut mode, true, [("fit", "适应窗口"), ("native", "1 : 1")], 1.0);
    *fit = mode == "fit";
    clicked
}

pub fn background_selector(ui: &mut egui::Ui, preference: &mut String) {
    // Keep the persisted gray key so existing preferences select the new preset.
    selector_inner(ui, preference, true, [("", "棋盘格"), ("gray", "Unity"), ("custom", "自定义")]);
}

/// Filled toolbar actions use the same height and text padding as theme tabs.
pub fn toolbar_button(ui: &egui::Ui, label: &str, update: bool) -> egui::Button<'static> {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let width = ui.painter().layout_no_wrap(label.to_owned(), font, Color32::WHITE).size().x.ceil() + 12.0;
    let fill = if update { rgb(210,40,40) } else { BLUE };
    egui::Button::new(RichText::new(label.to_owned()).color(Color32::WHITE))
        .fill(fill).stroke(Stroke::new(1.0_f32, fill))
        .corner_radius(egui::CornerRadius::same(4))
        .min_size(egui::vec2(width, 24.0))
}

pub fn preview_mode_selector(ui:&mut egui::Ui,dynamic:&mut bool) -> bool {
    let mut value=if *dynamic {"dynamic"} else {"static"}.to_owned();
    selector_inner(ui,&mut value,true,[("static","静态"),("dynamic","动态")]);
    let next=value=="dynamic";let changed=next!=*dynamic;*dynamic=next;changed
}

pub(crate) fn section_heading(ui: &mut egui::Ui, label: &str) {
    let color = if ui.visuals().dark_mode {
        Color32::from_rgb(105, 175, 255)
    } else {
        Color32::from_rgb(25, 85, 165)
    };
    ui.heading(RichText::new(label).color(color).strong());
}

pub(crate) fn green_outline_button(ui: &egui::Ui, label: &str) -> egui::Button<'static> {
    let green = if ui.visuals().dark_mode {
        egui::Color32::from_rgb(80, 210, 120)
    } else {
        egui::Color32::from_rgb(20, 125, 55)
    };
    egui::Button::new(egui::RichText::new(label.to_owned()).color(green))
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(1.0_f32, green))
}

pub(crate) fn preview_navigation_button(label:&str)->egui::Button<'_> {
    egui::Button::new(RichText::new(label).color(Color32::WHITE))
        .fill(BLUE).stroke(Stroke::new(1.0_f32,BLUE)).corner_radius(4.0)
}
fn selector_inner<const N:usize>(ui: &mut egui::Ui, preference: &mut String, compact: bool, labels: [(&str, &str); N]) {
    selector_inner_scaled(ui, preference, compact, labels, 1.0);
}

// Font sizes are supplied by the caller's style; scale the remaining geometry
// explicitly for controls embedded in a zoomable node canvas.
fn selector_inner_scaled<const N:usize>(ui: &mut egui::Ui, preference: &mut String, compact: bool, labels: [(&str, &str); N], scale: f32) -> bool {
    let size = if compact { SelectorSize::Compact } else { SelectorSize::Regular };
    selector_inner_sized(ui, preference, size, labels, scale,None)
}

enum SelectorSize {
    Regular,
    Compact,
    Small,
}

fn selector_inner_sized<const N: usize>(
    ui: &mut egui::Ui,
    preference: &mut String,
    size: SelectorSize,
    labels: [(&str, &str); N],
    scale: f32,
    background_alpha:Option<u8>,
) -> bool {
    let (height, radius, padding) = match size {
        SelectorSize::Regular => (30.0, 4.0, None),
        SelectorSize::Compact => (24.0, 4.0, Some(egui::vec2(6.0, 2.0))),
        SelectorSize::Small => (20.0, 3.0, Some(egui::vec2(5.0, 1.0))),
    };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let widths = labels.map(|(_, label)| {
        padding.map_or(208.0 * scale / N as f32, |padding| {
            ui.painter().layout_no_wrap(crate::localization::tr(label).to_owned(), font.clone(), BLUE)
                .size().x.ceil() + 2.0 * padding.x * scale
        })
    });
    let height = height * scale;
    let radius = (radius * scale).round() as u8;
    ui.allocate_ui_with_layout(egui::vec2(widths.iter().sum(), height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if let Some(padding) = padding { ui.spacing_mut().button_padding = padding * scale; }
        let mut clicked = false;
        for (index, (value, label)) in labels.into_iter().enumerate() {
            let selected = preference == value;
            let rounding = egui::CornerRadius {
                nw: if index == 0 { radius } else { 0 }, sw: if index == 0 { radius } else { 0 },
                ne: if index == N-1 { radius } else { 0 }, se: if index == N-1 { radius } else { 0 },
            };
            let fill=if selected{BLUE}else{ui.visuals().window_fill};
            let fill=background_alpha.map_or(fill,|alpha|{let [r,g,b,_]=fill.to_srgba_unmultiplied();Color32::from_rgba_unmultiplied(r,g,b,alpha)});
            let button = egui::Button::new(RichText::new(crate::localization::tr(label)).color(if selected { Color32::WHITE } else { BLUE }))
                .fill(fill)
                .stroke(Stroke::new(scale, BLUE)).corner_radius(rounding);
            let response = ui.add_sized([widths[index], height], button.wrap_mode(egui::TextWrapMode::Extend));
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, response.enabled(), selected, crate::localization::tr(label)));
            if response.clicked() { *preference = value.into(); clicked = true; }
        }
        clicked
    }).inner
}

/// Settings button using the shared, theme-tinted SVG asset.
pub fn preview_warning_details(ui:&mut egui::Ui,key:&str,label:&str,issues:&[String]) {
    if issues.is_empty() {return;}
    let id=ui.make_persistent_id(key);
    let mut open=ui.ctx().data_mut(|data|data.get_temp::<bool>(id)).unwrap_or(false);
    let color=ui.visuals().warn_fg_color;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x=4.0;
        let label=ui.add(egui::Label::new(RichText::new(format!("{label}: {}",issues.len())).color(color)).sense(egui::Sense::click()));
        let (rect,arrow)=ui.allocate_exact_size(egui::vec2(20.0,20.0),egui::Sense::click());
        crate::icons::paint(ui,if open {crate::icons::Icon::TriangleDown}else{crate::icons::Icon::TriangleRight},rect.shrink(2.0),color);
        if label.clicked() || arrow.clicked() {open=!open;}
    });
    ui.ctx().data_mut(|data|data.insert_temp(id,open));
    if open {
        let height=(ui.available_height()*0.25).clamp(40.0,160.0);
        egui::Frame::group(ui.style()).show(ui,|ui| {
            if ui.button(crate::localization::tr("复制错误详情")).clicked() {ui.ctx().copy_text(issues.join("\n"));}
            egui::ScrollArea::vertical().id_salt((key,"details")).max_height(height).show(ui,|ui| {
                for issue in issues {ui.add(egui::Label::new(RichText::new(issue).color(color)).wrap().selectable(true));}
            });
        });
    }
}

pub(crate) fn prepare_url_paste(ui: &egui::Ui, id: egui::Id) {
    if ui.is_enabled() && ui.memory(|memory| memory.has_focus(id)) {
        ui.input_mut(|input| {
            for event in &mut input.events {
                if let egui::Event::Paste(text) = event {
                    *text = crate::remote_file::decode_pasted_unicode(text);
                }
            }
        });
    }
}

pub(crate) fn paste_replace_menu(response: &egui::Response, text: &mut String) -> bool {
    if !response.enabled() { return false; }
    let mut changed = false;
    response.context_menu(|ui| {
        if ui.button(crate::localization::tr("粘贴")).clicked() {
            ui.close();
            if let Ok(pasted) = arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
                let pasted = crate::remote_file::decode_pasted_unicode(&pasted)
                    .replace("\r\n", " ").replace(['\r', '\n'], " ");
                if !pasted.is_empty() {
                    changed = *text != pasted;
                    *text = pasted;
                    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), response.id) {
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(
                            egui::text::CCursor::new(text.chars().count()),
                        )));
                        state.store(ui.ctx(), response.id);
                    }
                    response.request_focus();
                }
            }
        }
    });
    changed
}

pub fn settings_button(ui: &mut egui::Ui) -> egui::Response {
    toolbar_icon(ui, crate::icons::Icon::Gear, crate::localization::tr("设置"))
}

pub(crate) fn toolbar_icon(ui: &mut egui::Ui, icon: crate::icons::Icon, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let visuals = ui.style().interact(&response);
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 4.0, visuals.bg_fill);
    }
    crate::icons::paint(ui, icon,
        egui::Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0)), visuals.fg_stroke.color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label)
}

/// Lightweight preview toggle, aligned with the Inspector heading.
pub fn preview_toggle(ui: &mut egui::Ui, expanded: bool) -> egui::Response {
    let label = crate::localization::tr("预览");
    let font = egui::FontId::proportional(13.0);
    let color = ui.visuals().text_color();
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(galley.size().x + 30.0, 26.0), egui::Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 4.0, ui.visuals().widgets.hovered.bg_fill);
    }
    let icon = egui::pos2(rect.left() + 10.0, rect.center().y);
    let direction = if expanded { -1.0_f32 } else { 1.0_f32 };
    let stroke = egui::Stroke::new(1.4_f32, if response.hovered() { color } else { ui.visuals().weak_text_color() });
    ui.painter().add(egui::Shape::line(vec![
        icon + egui::vec2(-direction * 2.0, -4.0),
        icon + egui::vec2(direction * 2.0, 0.0),
        icon + egui::vec2(-direction * 2.0, 4.0),
    ], stroke));
    ui.painter().galley(egui::pos2(rect.left() + 21.0, rect.center().y - galley.size().y * 0.5), galley, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[derive(Clone, Copy)]
enum ToggleSwitchSize { Normal, Small }

/// Content-sized switch for regular controls.
pub fn compact_toggle_switch(ui: &mut egui::Ui, label: &str, value: &mut bool) -> egui::Response {
    toggle_switch_inner(ui, label, value, None, ToggleSwitchSize::Normal)
}

/// Small variant of the shared switch for dense toolbars.
pub fn small_toggle_switch(ui: &mut egui::Ui, label: &str, value: &mut bool) -> egui::Response {
    toggle_switch_inner(ui, label, value, None, ToggleSwitchSize::Small)
}

pub fn toggle_switch(ui: &mut egui::Ui, label: &str, value: &mut bool) -> egui::Response {
    let width = ui.available_width().max(48.0);
    toggle_switch_inner(ui, label, value, Some(width), ToggleSwitchSize::Normal)
}

fn toggle_switch_inner(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut bool,
    width: Option<f32>,
    size: ToggleSwitchSize,
) -> egui::Response {
    let color = ui.visuals().text_color();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let rail_height = ui.text_style_height(&egui::TextStyle::Button).clamp(14.0, 18.0);
    let (rail_width, rail_height, padding, gap) = match size {
        ToggleSwitchSize::Normal => (40.0, 24.0, 2.0, 8.0),
        ToggleSwitchSize::Small => (rail_height * 1.75, rail_height, 1.5, if label.is_empty() { 0.0 } else { 4.0 }),
    };
    let width = width.unwrap_or_else(|| {
        let text = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), color);
        text.size().x + rail_width + gap
    });
    let label_width=(width-rail_width-if label.is_empty(){0.0}else{gap}).max(1.0);
    let galley=ui.painter().layout(label.to_owned(),font,color,label_width);
    let height=match size{ToggleSwitchSize::Normal=>galley.size().y.max(26.0),ToggleSwitchSize::Small=>galley.size().y.max(rail_height)};
    let (rect,mut response)=ui.allocate_exact_size(egui::vec2(width,height),egui::Sense::click());
    if response.clicked() {*value=!*value;response.mark_changed();}
    response.widget_info(||egui::WidgetInfo::selected(egui::Role::CheckBox,ui.is_enabled(),*value,label));
    let rail=egui::Rect::from_center_size(egui::pos2(rect.right()-rail_width*0.5,rect.center().y),egui::vec2(rail_width,rail_height));
    let fill=if *value {rgb(45,125,250)} else if ui.visuals().dark_mode {rgb(62,62,66)} else {rgb(175,175,180)};
    ui.painter().rect_filled(rail,rail_height*0.5,fill);
    let t=ui.ctx().animate_bool(response.id,*value);
    let center=egui::pos2(rail.left()+rail_height*0.5+(rail_width-rail_height)*t,rail.center().y);
    ui.painter().circle_filled(center,rail_height*0.5-padding,if *value {Color32::WHITE} else {rgb(220,220,220)});
    ui.painter().galley(egui::pos2(rect.left(),rect.center().y-galley.size().y*0.5),galley,color);
    if response.has_focus() {ui.painter().rect_stroke(rail.expand(2.0),rail_height*0.5+2.0,Stroke::new(1.0_f32,BLUE),egui::StrokeKind::Outside);}
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn preview_space_selector(ui:&mut egui::Ui,three_dimensional:&mut bool) {
    preview_space_selector_scaled(ui, three_dimensional, 1.0);
}

pub fn preview_space_selector_scaled(ui:&mut egui::Ui,three_dimensional:&mut bool,scale:f32) {
    let mut value=if *three_dimensional {"3d"} else {"2d"}.to_owned();
    selector_inner_scaled(ui,&mut value,true,[("2d","2D"),("3d","3D")],scale);
    *three_dimensional=value=="3d";
}

#[derive(Clone,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(default)]
struct PreviewBackgroundSetting { mode:String, rgb:[u8;3] }
impl Default for PreviewBackgroundSetting {
    fn default()->Self {Self {mode:String::new(),rgb:[0;3]}}
}

/// All preview surfaces share this persisted preference; output backgrounds are separate.
pub fn shared_preview_background(ui:&mut egui::Ui,mode:&mut String,rgb:&mut [u8;3])->bool {
    use std::sync::{Mutex,OnceLock};
    static SETTING:OnceLock<Mutex<(PreviewBackgroundSetting,Option<String>)>>=OnceLock::new();
    let path=crate::app_cache::root().map(|p|p.join("preview_background.json"));
    let state=SETTING.get_or_init(|| {
        let mut setting=path.as_ref().and_then(|p|std::fs::read(p).ok())
            .and_then(|bytes|serde_json::from_slice::<PreviewBackgroundSetting>(&bytes).ok()).unwrap_or_default();
        if !matches!(setting.mode.as_str(),""|"gray"|"custom") {setting.mode.clear();}
        Mutex::new((setting,None))
    });
    let mut state=state.lock().unwrap_or_else(|e|e.into_inner());
    let old=state.0.clone();
    let mut current=old.clone();
    background_selector(ui,&mut current.mode);
    if current.mode=="custom" {crate::color_property::edit_rgb_live(ui, crate::localization::tr("背景色"), &mut current.rgb, None);}
    if current!=old {
        let saved=(||->Result<(),String>{
            let path=path.as_ref().ok_or_else(||"Cannot locate preview settings directory".to_owned())?;
            std::fs::create_dir_all(path.parent().unwrap()).map_err(|e|e.to_string())?;
            let bytes=serde_json::to_vec_pretty(&current).map_err(|e|e.to_string())?;
            std::fs::write(path,bytes).map_err(|e|e.to_string())
        })();
        state.1=saved.err();
        state.0=current;
        let viewports=ui.ctx().input(|input|input.raw.viewports.keys().copied().collect::<Vec<_>>());
        for viewport in viewports {ui.ctx().request_repaint_of(viewport);}
    }
    let changed=*mode!=state.0.mode || *rgb!=state.0.rgb;
    *mode=state.0.mode.clone();*rgb=state.0.rgb;
    if let Some(error)=&state.1 {ui.colored_label(ui.visuals().warn_fg_color,crate::localization::tr("预览背景设置保存失败")).on_hover_text(error);}
    changed
}

/// Shared upward zoom menu, matching the translucent preview badges.
pub(crate) fn zoom_preset_menu(ui:&mut egui::Ui,badge:egui::Rect,zoom:f32,text_right:f32)->Option<f32> {
    zoom_preset_menu_with_fit(ui, badge, zoom, text_right, None).flatten()
}

/// Returns an inner `None` when the user selects Fit to window.
pub(crate) fn zoom_preset_menu_with_fit(
    ui: &mut egui::Ui,
    badge: egui::Rect,
    zoom: f32,
    text_right: f32,
    fitting: Option<bool>,
) -> Option<Option<f32>> {
    let id=ui.id().with("preview_zoom_presets");
    let response=ui.interact(badge,id.with("button"),egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked(){egui::Popup::toggle_id(ui.ctx(), id);}
    let ratio_width=ui.painter().layout_no_wrap(format!("{:.0}%",zoom*100.0),egui::FontId::proportional(13.0),Color32::WHITE).size().x;
    let fit_label = crate::localization::tr("适应窗口");
    let option_width = ["300%", if fitting.is_some() { fit_label } else { "" }]
        .into_iter()
        .map(|label| ui.painter().layout_no_wrap(label.into(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x)
        .fold(0.0_f32, f32::max);
    let menu_width=(option_width+24.0).ceil();
    let mut anchor=response.clone();
    anchor.rect=egui::Rect::from_center_size(egui::pos2(text_right-ratio_width*0.5,badge.center().y),egui::vec2(menu_width,badge.height()));
    let mut selected=None;
    ui.scope(|ui|{
        let visuals=&mut ui.style_mut().visuals;
        visuals.window_fill=Color32::from_black_alpha(128);
        visuals.window_stroke=egui::Stroke::NONE;
        visuals.window_shadow=egui::epaint::Shadow::NONE;
        let highlight_text = if visuals.dark_mode { Color32::WHITE } else { Color32::from_rgb(16, 31, 50) };
        visuals.widgets.inactive.fg_stroke.color = Color32::WHITE;
        visuals.widgets.hovered.fg_stroke.color = highlight_text;
        visuals.widgets.active.fg_stroke.color = highlight_text;
        visuals.selection.stroke.color = highlight_text;
        crate::egui_compat::popup_above_or_below_widget(ui,id,&anchor,crate::egui_compat::AboveOrBelow::Above,egui::PopupCloseBehavior::CloseOnClickOutside,|ui|{
            egui::ScrollArea::vertical().max_height(280.0).show(ui,|ui|{
                if let Some(fitting) = fitting {
                    if ui.selectable_label(fitting, fit_label).clicked() {
                        selected = Some(None);
                    }
                }
                for percent in [300,200,150,125,100,75,50,25,10] {
                    let value=percent as f32/100.0;
                    let active = fitting != Some(true) && (zoom - value).abs() < 0.0001;
                    if ui.selectable_label(active, format!("{percent}%")).clicked(){
                        selected=Some(Some(value));
                    }
                }
            });
        });
    });
    if selected.is_some(){egui::Popup::close_all(ui.ctx());ui.ctx().request_repaint();}
    selected
}
