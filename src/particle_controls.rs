//! Shared particle transport overlay; time dragging asks the simulation to seek.
use eframe::egui;
use crate::{icons::Icon,localization::tr};
#[derive(Clone,Copy)]
pub(crate) enum Action { Toggle, Restart, Stop, Seek(f32) }
pub(crate) struct Output { pub action:Option<Action>,pub hovered:bool }
pub(crate) fn show(ui:&mut egui::Ui,canvas:egui::Rect,salt:&str,playing:bool,time:f32,busy:bool,enabled:bool,path:Option<&str>,detail:Option<String>)->Output {
    let mut action=None;
    let area=egui::Area::new(ui.id().with(salt)).order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_BOTTOM).fixed_pos(canvas.right_bottom()-egui::vec2(10.,10.))
        .constrain_to(canvas.shrink(2.)).movable(false).show(ui.ctx(),|ui|{
            egui::Frame::popup(ui.style()).show(ui,|ui|{
                ui.label(tr("粒子播放"));
                ui.horizontal(|ui|{
                    let button=|ui:&mut egui::Ui,icon:Icon,label:&str,enabled:bool|{
                        let response=ui.add_enabled(enabled,egui::Button::new("").min_size(egui::vec2(28.,28.)));
                        response.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,enabled,label));
                        crate::icons::paint(ui,icon,response.rect.shrink(5.),ui.visuals().text_color().gamma_multiply(if enabled{1.}else{0.35}));
                        response.on_hover_text(label).clicked()
                    };
                    if button(ui,if playing{Icon::Pause}else{Icon::Play},tr(if playing{"暂停"}else{"播放"}),!busy&&(enabled||playing)){action=Some(Action::Toggle);}
                    if button(ui,Icon::Replay,tr("重播"),true){action=Some(Action::Restart);}
                    if button(ui,Icon::Stop,tr("停止"),true){action=Some(Action::Stop);}
                });
                ui.horizontal(|ui|{
                    ui.label(tr("时间"));
                    let mut target=time;
                    let response=ui.add_enabled(!playing,egui::DragValue::new(&mut target).speed(0.02).range(0.0..=f32::MAX).fixed_decimals(2).suffix(" s"));
                    if response.changed()&&target.is_finite(){action=Some(Action::Seek(target));}
                    if busy{ui.spinner();}
                });
                if let Some(detail)=detail{ui.small(detail);}
                if let Some(path)=path{ui.small(path);}
            });
        });
    let hovered=ui.input(|input|input.pointer.interact_pos().is_some_and(|p|area.response.rect.contains(p)));
    Output{action,hovered}
}

pub(crate) fn statistics(alive:usize)->String{format!("{}: {}",tr("当前激活数量"),alive)}
