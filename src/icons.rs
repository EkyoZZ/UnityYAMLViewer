//! Reusable SVG assets embedded in the executable; white strokes accept theme tinting.
use eframe::egui;
use eframe::emath::GuiRounding;

#[derive(Clone, Copy)]
pub enum Icon { Book, Television, Locate, Trash, AddLayer, Move, Microphone, Gear, Globe, BackgroundTasks, EditList, Eye, EyeOff, Hand, Play, Pause, Stop, Replay, Next, Previous, TrimPlay, MarkStart, MarkEnd, ChevronLeft, ChevronRight, TriangleRight, TriangleDown, Search, Filter, Close, Return, Minus, TabGroup, SelectionRect, SelectionEllipse, SelectionLasso, SelectionPolygon, Pencil, Brush, Eraser, Eyedropper, RectangleTool, LineTool, Lock, Unlock, PaintBucket, VectorShape, VectorPath, PathSelection, PathSelectionFilled, VectorTriangle, PenNib, PenFree, PenCurve, PenAdd, PenDelete, PenConvert, Type }

/// Pass None to restore the vector artwork for either toolbar independently.
pub(crate) fn toolbar_symbol(ui: &mut egui::Ui, emoji: Option<&str>, icon: Icon) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
    if let Some(text) = emoji {
        // Keep font line metrics out of the toolbar's layout.
        // The open book glyph sits below the visual center in Segoe UI Emoji.
        let offset_y = if matches!(icon, Icon::Book) { -3.0 } else { 0.0 };
        ui.painter().text(
            rect.center() + egui::vec2(0.0, offset_y),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(24.0),
            ui.visuals().text_color(),
        );
    } else {
        paint(ui, icon, rect, ui.visuals().text_color());
    }
}

/// Tiny settings glyphs need a full pixel stroke and a readable center opening.
/// Paint the six-tooth outline directly at the display DPI, without an SVG texture.
pub(crate) fn paint_small_gear(ui:&egui::Ui,rect:egui::Rect,color:egui::Color32){
    let dpi=ui.pixels_per_point();
    let stroke_pixels=dpi.round().max(1.0);
    let phase=if stroke_pixels as i32%2==0 {0.0}else{0.5};
    let snap=|value:f32|((value*dpi-phase).round()+phase)/dpi;
    let center=egui::pos2(snap(rect.center().x),snap(rect.center().y));
    let stroke=egui::Stroke::new(stroke_pixels/dpi,color);
    let outer=((rect.width().min(rect.height())-stroke.width)*0.5).max(stroke.width);
    let mut points=Vec::with_capacity(24);
    for tooth in 0..6 {
        let angle=-std::f32::consts::FRAC_PI_2+tooth as f32*std::f32::consts::TAU/6.0;
        for (offset,radius) in [(-0.38,outer*0.76),(-0.20,outer),(0.20,outer),(0.38,outer*0.76)] {
            points.push(center+egui::vec2((angle+offset).cos(),(angle+offset).sin())*radius);
        }
    }
    ui.painter().add(egui::Shape::closed_line(points,stroke));
    ui.painter().circle_stroke(center,(outer*0.31).max(stroke.width),stroke);
}

pub(crate) fn paint_layer_button(ui: &egui::Ui, rect: egui::Rect, color: egui::Color32, add: bool) {
    let dpi = ui.ctx().pixels_per_point();
    let side = rect.width().min(rect.height());
    let rect = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side));
    let pixels = (1.25 * dpi).round().max(1.);
    let phase = if pixels as i32 % 2 == 0 { 0. } else { 0.5 };
    let snap = |value: f32| ((value * dpi - phase).round() + phase) / dpi;
    let p = |x, y| egui::pos2(snap(rect.left() + x * side / 16.), snap(rect.top() + y * side / 16.));
    let stroke = egui::Stroke::new(pixels / dpi, color);
    let painter = ui.painter();
    painter.rect_stroke(egui::Rect::from_min_max(p(2., 2.), p(14., 14.)), 0., stroke, egui::StrokeKind::Middle);
    painter.line_segment([p(5., 8.), p(11., 8.)], stroke);
    if add {
        painter.line_segment([p(8., 5.), p(8., 11.)], stroke);
    }
}

pub(crate) fn paint_star(ui:&egui::Ui,rect:egui::Rect,color:egui::Color32,filled:bool){
    let center=rect.center();let radius=rect.width().min(rect.height())*0.46;
    let points:Vec<_>=(0..10).map(|i|{
        let angle=-std::f32::consts::FRAC_PI_2+i as f32*std::f32::consts::PI/5.0;
        center+egui::vec2(angle.cos(),angle.sin())*radius*if i%2==0{1.0}else{0.44}
    }).collect();
    if filled {for i in 0..10 {ui.painter().add(egui::Shape::convex_polygon(
        vec![center,points[i],points[(i+1)%10]],color,egui::Stroke::NONE,
    ));}}
    ui.painter().add(egui::Shape::closed_line(points,egui::Stroke::new(1.25,color)));
}

pub fn paint(ui: &egui::Ui, icon: Icon, rect: egui::Rect, color: egui::Color32) {
    if matches!(icon,Icon::Return){paint_return(ui,rect,color);return;}
    if matches!(icon,Icon::Play|Icon::Pause|Icon::Stop|Icon::Next|Icon::Previous|Icon::TriangleRight|Icon::TriangleDown|Icon::ChevronLeft|Icon::ChevronRight){
        paint_playback(ui,icon,rect,color);
        return;
    }
    if matches!(icon, Icon::AddLayer) {
        paint_layer_button(ui, rect, color, true);
        return;
    }
    if matches!(icon, Icon::Eye | Icon::EyeOff) {
        let dpi = ui.ctx().pixels_per_point();
        let side = rect.width().min(rect.height());
        let center = rect.center().round_to_pixels(dpi);
        let point = |x: f32, y: f32| center + egui::vec2(x, y) * (side / 24.0);
        let painter = ui.painter();
        let stroke = egui::Stroke::new((1.35 * dpi).round().max(1.0) / dpi, color);
        let curve = |points: [(f32, f32); 4]| {
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                points.map(|(x, y)| point(x, y)), false, egui::Color32::TRANSPARENT, stroke,
            ));
        };
        if matches!(icon, Icon::Eye) {
            curve([(-10.0, 0.0), (-5.0, -8.0), (5.0, -8.0), (10.0, 0.0)]);
            curve([(10.0, 0.0), (5.0, 8.0), (-5.0, 8.0), (-10.0, 0.0)]);
            painter.circle_stroke(center, side * 3.0 / 24.0, stroke);
        } else {
            curve([(-2.0, -5.7), (3.0, -7.0), (7.2, -4.5), (10.0, 0.0)]);
            curve([(10.0, 0.0), (9.0, 1.6), (7.8, 2.7), (6.6, 3.7)]);
            curve([(-5.6, -5.0), (-7.5, -4.0), (-9.0, -1.6), (-10.0, 0.0)]);
            curve([(-10.0, 0.0), (-6.6, 5.8), (0.0, 7.5), (5.5, 4.6)]);
            painter.line_segment([point(-9.0, -9.0), point(9.0, 9.0)], stroke);
        }
        return;
    }
    if matches!(icon,Icon::Move|Icon::Pencil|Icon::Brush|Icon::Eraser|Icon::Search|Icon::Filter|Icon::Trash|Icon::Lock|Icon::Unlock|Icon::Eyedropper|Icon::RectangleTool|Icon::LineTool|Icon::PaintBucket|Icon::VectorShape|Icon::VectorPath|Icon::PathSelection|Icon::PathSelectionFilled|Icon::VectorTriangle|Icon::PenNib|Icon::PenFree|Icon::PenCurve|Icon::PenAdd|Icon::PenDelete|Icon::PenConvert|Icon::Type){
        let dpi=ui.ctx().pixels_per_point();let side=rect.width().min(rect.height());let rect=egui::Rect::from_center_size(rect.center(),egui::Vec2::splat(side));
        let pixels=(1.25*dpi).round().max(1.);let width=pixels/dpi;let phase=if pixels as i32%2==0{0.}else{0.5};
        let p=|x:f32,y:f32|{let q=egui::pos2(rect.left()+x/16.*side,rect.top()+y/16.*side);egui::pos2(((q.x*dpi-phase).round()+phase)/dpi,((q.y*dpi-phase).round()+phase)/dpi)};
        let stroke=egui::Stroke::new(width,color);let painter=ui.painter();
        let polyline = |points: &[(f32, f32)]| {
            painter.add(egui::Shape::line(points.iter().map(|&(x, y)| p(x, y)).collect(), stroke));
        };
        match icon{
            Icon::Lock|Icon::Unlock=>{painter.rect_stroke(egui::Rect::from_min_max(p(3.,7.),p(13.,15.)),1./dpi,stroke,egui::StrokeKind::Middle);let shackle=if matches!(icon,Icon::Lock){vec![p(5.,7.),p(5.,4.),p(6.,2.),p(10.,2.),p(11.,4.),p(11.,7.)]}else{vec![p(6.,7.),p(6.,4.),p(7.,2.),p(11.,2.),p(12.,4.),p(12.,5.)]};painter.add(egui::Shape::line(shackle,stroke));painter.circle_filled(p(8.,10.),width*0.8,color);painter.line_segment([p(8.,10.),p(8.,12.)],stroke);},
            Icon::Move=>{painter.line_segment([p(8.,2.),p(8.,14.)],stroke);painter.line_segment([p(2.,8.),p(14.,8.)],stroke);for points in [vec![p(8.,0.5),p(5.,4.),p(11.,4.)],vec![p(8.,15.5),p(5.,12.),p(11.,12.)],vec![p(0.5,8.),p(4.,5.),p(4.,11.)],vec![p(15.5,8.),p(12.,5.),p(12.,11.)]]{painter.add(egui::Shape::convex_polygon(points,color,egui::Stroke::NONE));}},
            Icon::Pencil => {
                polyline(&[(1.5, 14.5), (3., 10.), (11.5, 1.5), (14.5, 4.5), (6., 13.), (1.5, 14.5)]);
                polyline(&[(3., 10.), (6., 13.)]);
                polyline(&[(9.5, 3.5), (12.5, 6.5)]);
            }
            Icon::Brush => {
                painter.add(egui::Shape::convex_polygon(
                    vec![p(6., 8.), p(13.5, 1.), p(15., 2.5), p(8.5, 10.)],
                    color, egui::Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![p(4.5, 9.5), p(7., 10.5), p(7., 12.5), p(5.5, 14.), p(1., 15.), p(2.5, 12.5), p(3., 10.5)],
                    color, egui::Stroke::NONE,
                ));
            }
            Icon::Eraser=>{painter.add(egui::Shape::closed_line(vec![p(1.,10.),p(9.,2.),p(15.,8.),p(9.,14.),p(5.,14.)],stroke));painter.line_segment([p(5.,6.),p(11.,12.)],stroke);},
            Icon::Search=>{let a=p(1.,1.);let b=p(11.,11.);painter.circle_stroke((a+b.to_vec2())/2.,(b.x-a.x)/2.,stroke);painter.line_segment([p(10.,10.),p(15.,15.)],egui::Stroke::new(width*1.5,color));},
            Icon::Filter=>{polyline(&[(1.,2.),(15.,2.),(10.,8.),(10.,14.),(6.,12.),(6.,8.),(1.,2.)]);},
            Icon::Trash=>{painter.line_segment([p(2.,4.),p(14.,4.)],stroke);painter.add(egui::Shape::line(vec![p(6.,3.),p(6.,1.),p(10.,1.),p(10.,3.)],stroke));painter.add(egui::Shape::line(vec![p(4.,6.),p(4.,14.),p(12.,14.),p(12.,6.)],stroke));for x in [7.,9.]{painter.line_segment([p(x,7.),p(x,12.)],stroke);}},
            Icon::Eyedropper => {
                polyline(&[(8., 5.), (12., 1.), (14., 1.), (15., 3.), (11., 7.)]);
                polyline(&[(7., 4.), (12., 9.)]);
                polyline(&[(8., 6.), (2., 12.), (2., 14.), (4., 14.), (10., 8.)]);
                polyline(&[(2., 14.), (1., 15.)]);
            }
            Icon::RectangleTool => {
                painter.rect_stroke(egui::Rect::from_min_max(p(3., 4.), p(13., 12.)), 0., stroke, egui::StrokeKind::Middle);
                polyline(&[(1., 2.), (5., 2.)]);
                polyline(&[(3., 0.5), (3., 3.5)]);
                polyline(&[(11., 14.), (15., 14.)]);
                polyline(&[(13., 12.5), (13., 15.5)]);
            }
            Icon::LineTool => {
                polyline(&[(3., 13.), (13., 3.)]);
                polyline(&[(2., 11.), (2., 14.), (5., 14.)]);
                polyline(&[(11., 2.), (14., 2.), (14., 5.)]);
            }
            Icon::PaintBucket => {
                polyline(&[(5., 2.), (12., 8.), (7., 13.), (5., 13.), (1., 9.), (1., 7.), (5., 2.)]);
                polyline(&[(2., 8.), (12., 8.)]);
                polyline(&[(5., 1.), (8., 6.)]);
                painter.add(egui::Shape::convex_polygon(vec![p(14., 9.), p(16., 13.), p(14., 15.), p(12., 13.)], color, egui::Stroke::NONE));
            }
            Icon::VectorShape => {
                painter.rect_stroke(egui::Rect::from_min_max(p(2., 3.), p(14., 13.)), 0., stroke, egui::StrokeKind::Inside);
            }
            Icon::VectorPath => {
                polyline(&[(2.5, 12.5), (7.5, 3.), (13.5, 9.)]);
                for (x, y) in [(2.5, 12.5), (7.5, 3.), (13.5, 9.)] {
                    painter.rect_filled(egui::Rect::from_center_size(p(x, y), egui::Vec2::splat(width * 2.8)), 0., color);
                }
            }
            Icon::PathSelectionFilled => {
                painter.add(egui::Shape::convex_polygon(
                    vec![p(3., 1.), p(13.5, 9.5), p(8.5, 9.5), p(3., 13.)],
                    color,
                    egui::Stroke::NONE,
                ));
                painter.line_segment([p(7.5, 8.5), p(10., 14.)], egui::Stroke::new(width * 1.8, color));
            }
            Icon::PathSelection => {
                painter.add(egui::Shape::closed_line(
                    vec![p(3., 1.), p(13., 9.), p(9., 9.), p(11., 14.), p(9., 15.), p(7., 10.), p(3., 13.)],
                    stroke,
                ));
            }
            Icon::VectorTriangle => polyline(&[(8., 2.), (14., 13.), (2., 13.), (8., 2.)]),
            Icon::PenConvert => {
                polyline(&[(3., 13.), (7., 3.), (13., 11.)]);
                painter.circle_filled(p(7., 3.), width, color);
            }
            Icon::PenNib | Icon::PenFree | Icon::PenCurve | Icon::PenAdd | Icon::PenDelete => {
                polyline(&[(3., 13.), (5., 6.), (11., 2.), (14., 5.), (10., 11.), (3., 13.)]);
                polyline(&[(3., 13.), (8., 8.)]);
                painter.circle_filled(p(8., 8.), width * 0.85, color);
                polyline(&[(10., 3.), (13., 6.)]);
                match icon {
                    Icon::PenAdd | Icon::PenDelete => {
                        polyline(&[(11., 13.), (16., 13.)]);
                        if matches!(icon, Icon::PenAdd) {
                            polyline(&[(13.5, 10.5), (13.5, 15.5)]);
                        }
                    }
                    Icon::PenFree => polyline(&[(0.5, 9.), (2., 6.), (0.5, 4.), (2., 1.5)]),
                    Icon::PenCurve => polyline(&[(9., 15.5), (12., 15.), (14.5, 13.), (15.5, 10.)]),
                    _ => {}
                }
            }
            Icon::Type => {
                polyline(&[(3., 5.), (3., 2.5), (13., 2.5), (13., 5.)]);
                painter.line_segment([p(8., 2.5), p(8., 13.)], egui::Stroke::new(width * 1.5, color));
                polyline(&[(5.5, 13.), (10.5, 13.)]);
            }
            _=>{}
        }return;
    }
    if matches!(icon,Icon::SelectionRect|Icon::SelectionEllipse|Icon::SelectionLasso|Icon::SelectionPolygon) {
        let p=|x:f32,y:f32|egui::pos2(rect.left()+x/24.*rect.width(),rect.top()+y/24.*rect.height()).round_to_pixels(ui.ctx().pixels_per_point());
        let stroke=egui::Stroke::new(1.7_f32,color);
        let mut points=match icon {
            Icon::SelectionRect=>vec![p(3.,4.),p(21.,4.),p(21.,20.),p(3.,20.)],
            Icon::SelectionEllipse=>(0..40).map(|i|{let a=i as f32*std::f32::consts::TAU/40.;p(12.+10.*a.cos(),12.+8.*a.sin())}).collect(),
            Icon::SelectionPolygon=>vec![p(3.,18.),p(6.,4.),p(21.,8.),p(17.,21.)],
            _=>(0..40).map(|i|{let a=i as f32*std::f32::consts::TAU/40.;p(12.+(9.+a.sin())*a.cos(),10.+7.*a.sin())}).collect(),
        };
        points.push(points[0]);
        ui.painter().add(egui::Shape::line(points,stroke));
        if matches!(icon,Icon::SelectionLasso){ui.painter().add(egui::Shape::line(vec![p(7.,16.),p(6.,21.),p(10.,23.),p(13.,19.)],stroke));}
        return;
    }
    // Keep Next's triangle and bar at their original scale; TrimPlay adds a bar.
    let rect = if matches!(icon, Icon::TrimPlay) {
        egui::Rect::from_center_size(rect.center(), egui::vec2(rect.height()*28.0/24.0, rect.height()))
    } else { rect };
    let source = match icon {
        Icon::Trash => egui::include_image!("../assets/icons/trash.svg"),
        Icon::Locate => egui::include_image!("../assets/icons/locate.svg"),
        Icon::AddLayer => egui::include_image!("../assets/icons/add-layer.svg"),
        Icon::Move => egui::include_image!("../assets/icons/move.svg"),
        Icon::SelectionRect => egui::include_image!("../assets/icons/selection-rect.svg"),
        Icon::SelectionEllipse => egui::include_image!("../assets/icons/selection-ellipse.svg"),
        Icon::SelectionLasso => egui::include_image!("../assets/icons/selection-lasso.svg"),
        Icon::SelectionPolygon => egui::include_image!("../assets/icons/selection-polygon.svg"),
        Icon::Pencil => egui::include_image!("../assets/icons/pencil.svg"),
        Icon::Brush => egui::include_image!("../assets/icons/brush.svg"),
        Icon::Eraser => egui::include_image!("../assets/icons/eraser.svg"),
        Icon::Eyedropper => egui::include_image!("../assets/icons/eyedropper.svg"),
        Icon::Lock => egui::include_image!("../assets/icons/lock.svg"),
        Icon::Unlock => egui::include_image!("../assets/icons/unlock.svg"),
        Icon::LineTool => egui::include_image!("../assets/icons/line-tool.svg"),
        Icon::RectangleTool => egui::include_image!("../assets/icons/rectangle-tool.svg"),
        Icon::PaintBucket => egui::include_image!("../assets/icons/paint-bucket.svg"),
        Icon::Filter | Icon::VectorShape | Icon::VectorPath | Icon::PathSelection | Icon::PathSelectionFilled | Icon::VectorTriangle | Icon::PenNib | Icon::PenFree | Icon::PenCurve | Icon::PenAdd | Icon::PenDelete | Icon::PenConvert | Icon::Type => unreachable!("painted as paths"),
        Icon::Television => egui::include_image!("../assets/icons/television.svg"),
        Icon::Book => egui::include_image!("../assets/icons/book.svg"),
        Icon::Microphone => egui::include_image!("../assets/icons/microphone.svg"),
        Icon::TabGroup => egui::include_image!("../assets/icons/tab-group.svg"),
        Icon::Minus => egui::include_image!("../assets/icons/minus.svg"),
        Icon::Search => egui::include_image!("../assets/icons/search.svg"),
        Icon::Close => egui::include_image!("../assets/icons/close.svg"),
        Icon::Return => egui::include_image!("../assets/icons/return.svg"),
        Icon::EditList => egui::include_image!("../assets/icons/edit-list.svg"),
        Icon::BackgroundTasks => egui::include_image!("../assets/icons/background-tasks.svg"),
        Icon::Gear => egui::include_image!("../assets/icons/gear.svg"),
        Icon::Globe => egui::include_image!("../assets/icons/globe.svg"),
        Icon::EyeOff => egui::include_image!("../assets/icons/eye-off.svg"),
        Icon::Eye => egui::include_image!("../assets/icons/eye.svg"),
        Icon::Hand => egui::include_image!("../assets/icons/hand.svg"),
        Icon::Play => egui::include_image!("../assets/icons/play.svg"),
        Icon::ChevronLeft => egui::include_image!("../assets/icons/chevron-left.svg"),
        Icon::ChevronRight => egui::include_image!("../assets/icons/chevron-right.svg"),
        Icon::Next | Icon::Previous => egui::include_image!("../assets/icons/next.svg"),
        Icon::TrimPlay => egui::include_image!("../assets/icons/trim-play.svg"),
        Icon::MarkStart => egui::include_image!("../assets/icons/mark-start.svg"),
        Icon::MarkEnd => egui::include_image!("../assets/icons/mark-end.svg"),
        Icon::Replay => egui::include_image!("../assets/icons/replay.svg"),
        Icon::Stop => egui::include_image!("../assets/icons/stop.svg"),
        Icon::Pause => egui::include_image!("../assets/icons/pause.svg"),
        Icon::TriangleRight => egui::include_image!("../assets/icons/triangle-right.svg"),
        Icon::TriangleDown => egui::include_image!("../assets/icons/triangle-down.svg"),
    };
    let mut image=egui::Image::new(source).fit_to_exact_size(rect.size()).tint(color);
    if matches!(icon,Icon::Previous) {image=image.uv(egui::Rect::from_min_max(egui::pos2(1.0,0.0),egui::pos2(0.0,1.0)));}
    if matches!(icon,Icon::Gear) && rect.width()*ui.pixels_per_point()<16.0 {
        if let Some(texture)=legacy_small_gear(ui.ctx(),(rect.width()*ui.pixels_per_point()).round().max(1.0) as u32){
            ui.painter().image(texture.id(),rect,egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.0,1.0)),color);
        }else{image.paint_at(ui,rect);}
    }else{image.paint_at(ui,rect);}
}

// Match the pre-upgrade SVG path for tiny gears, including its alpha conversion.
fn legacy_small_gear(ctx:&egui::Context,pixels:u32)->Option<egui::TextureHandle>{
    use resvg::usvg::TreeParsing;
    let id=egui::Id::new(("legacy_small_gear",pixels));
    if let Some(texture)=ctx.data(|data|data.get_temp::<egui::TextureHandle>(id)){return Some(texture);}
    let mut tree=resvg::usvg::Tree::from_data(include_bytes!("../assets/icons/gear.svg"),&resvg::usvg::Options::default()).ok()?;
    let size=tree.size.to_int_size().scale_to(resvg::tiny_skia::IntSize::from_wh(pixels,pixels)?);
    let mut pixmap=resvg::tiny_skia::Pixmap::new(size.width(),size.height())?;
    tree.size=size.to_size();
    resvg::Tree::from_usvg(&tree).render(Default::default(),&mut pixmap.as_mut());
    let image=egui::ColorImage::from_rgba_unmultiplied([size.width() as usize,size.height() as usize],pixmap.data());
    let texture=ctx.load_texture(format!("legacy_small_gear_{pixels}"),image,egui::TextureOptions::LINEAR);
    ctx.data_mut(|data|data.insert_temp(id,texture.clone()));Some(texture)
}

/// Small playback/disclosure symbols are final-resolution vector geometry.
/// Snap filled edges to physical pixels rather than resampling a tiny SVG tile.
fn paint_playback(ui:&egui::Ui,icon:Icon,rect:egui::Rect,color:egui::Color32){
    let ppp=ui.ctx().pixels_per_point();
    let snap=|p:egui::Pos2|egui::pos2((p.x*ppp).round()/ppp,(p.y*ppp).round()/ppp);
    let r=rect.shrink(rect.width().min(rect.height())/9.0);
    let fill_rect=|rect:egui::Rect,radius:f32|{ui.painter().rect_filled(egui::Rect::from_min_max(snap(rect.min),snap(rect.max)),radius,color);};
    let triangle=|points:[egui::Pos2;3]|{ui.painter().add(egui::Shape::convex_polygon(points.into_iter().map(snap).collect(),color,egui::Stroke::NONE));};
    match icon{
        Icon::Play=>{
            let r=egui::Rect::from_center_size(r.center()+egui::vec2(r.width()*0.05,0.0),egui::vec2(r.width()*0.8,r.height()));
            triangle([r.left_top(),r.left_bottom(),r.right_center()]);
        },
        Icon::Pause=>{
            let width=r.width()*0.28;
            fill_rect(egui::Rect::from_min_max(r.min,egui::pos2(r.left()+width,r.bottom())),0.5);
            fill_rect(egui::Rect::from_min_max(egui::pos2(r.right()-width,r.top()),r.max),0.5);
        },
        Icon::Stop=>fill_rect(r,0.75),
        Icon::Next|Icon::Previous=>{
            let p=|x:f32,y:f32|egui::pos2(if matches!(icon,Icon::Previous){r.right()-x*r.width()}else{r.left()+x*r.width()},r.top()+y*r.height());
            triangle([p(0.0,0.0),p(0.0,1.0),p(0.68,0.5)]);
            fill_rect(egui::Rect::from_two_pos(p(0.78,0.0),p(1.0,1.0)),0.5);
        },
        Icon::TriangleRight=>triangle([r.left_top(),r.left_bottom(),r.right_center()]),
        Icon::TriangleDown=>triangle([r.left_top(),r.right_top(),r.center_bottom()]),
        Icon::ChevronLeft|Icon::ChevronRight=>{
            let pixels=(1.5*ppp).round().max(1.0);
            let phase=if pixels as i32%2==0{0.0}else{0.5};
            let align=|p:egui::Pos2|egui::pos2(((p.x*ppp-phase).round()+phase)/ppp,((p.y*ppp-phase).round()+phase)/ppp);
            let r=r.shrink2(egui::vec2(r.width()*0.2,r.height()*0.05));
            let points=if matches!(icon,Icon::ChevronRight){[r.left_top(),r.right_center(),r.left_bottom()]}else{[r.right_top(),r.left_center(),r.right_bottom()]};
            ui.painter().add(egui::Shape::line(points.into_iter().map(align).collect(),egui::Stroke::new(pixels/ppp,color)));
        },
        _=>unreachable!("playback icon"),
    }
}

/// Square vector-icon button shared by compact toolbar controls.
pub fn button(ui: &mut egui::Ui, icon: Icon, tooltip: &str) -> egui::Response {
    let response = ui.add_sized([28.0, 28.0], egui::Button::new(""));
    paint(ui, icon, response.rect.shrink(7.0), ui.visuals().text_color());
    response.on_hover_text(tooltip)
}

fn paint_return(ui:&egui::Ui,rect:egui::Rect,color:egui::Color32){
    let side=rect.width().min(rect.height());let origin=rect.center()-egui::vec2(side,side)/2.0;
    let p=|x:f32,y:f32|origin+egui::vec2(x,y)*(side/24.0);
    let curve=|t:f32,points:[egui::Pos2;4]|{
        let u=1.0-t;
        egui::pos2(u*u*u*points[0].x+3.0*u*u*t*points[1].x+3.0*u*t*t*points[2].x+t*t*t*points[3].x,u*u*u*points[0].y+3.0*u*u*t*points[1].y+3.0*u*t*t*points[2].y+t*t*t*points[3].y)
    };
    let outer=[p(10.,7.),p(23.,6.),p(26.,14.),p(19.,23.)];
    let inner=[p(10.,13.),p(19.,12.),p(23.,16.),p(19.,23.)];
    let mut mesh=egui::epaint::Mesh::default();let mut edge_a=Vec::new();let mut edge_b=Vec::new();
    for i in 0..=24 {let t=i as f32/24.;let a=curve(t,outer);let b=curve(t,inner);edge_a.push(a);edge_b.push(b);for pos in [a,b]{mesh.vertices.push(egui::epaint::Vertex{pos,uv:egui::epaint::WHITE_UV,color});}if i>0 {let j=(i*2) as u32;mesh.add_triangle(j-2,j-1,j);mesh.add_triangle(j-1,j+1,j);}}
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().add(egui::Shape::line(edge_a,egui::Stroke::new(0.7_f32,color)));
    ui.painter().add(egui::Shape::line(edge_b,egui::Stroke::new(0.7_f32,color)));
    ui.painter().add(egui::Shape::convex_polygon(vec![p(1.,10.),p(11.,0.),p(11.,20.)],color,egui::Stroke::NONE));
}
