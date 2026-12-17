//! Compact audio-only floating player. The middle region owns all extra height.
use super::*;
#[derive(Default,Clone)]
pub(crate) struct State {
    pub known_audio:bool,
    pub items:Vec<(usize,String)>,pub current:usize,pub mode:u8,
    pub pick:Option<usize>,pub mode_changed:bool,list_open:bool,
}
pub(super) fn render(player:&mut Preview,ui:&mut egui::Ui,path:&Path){
    if floating::glass_active(ui.ctx()){
        let widgets=&mut ui.visuals_mut().widgets;
        for (visual,alpha) in [(&mut widgets.inactive,0.28),(&mut widgets.hovered,0.48),(&mut widgets.active,0.62)]{
            visual.bg_fill=visual.bg_fill.gamma_multiply(alpha);
            visual.weak_bg_fill=visual.weak_bg_fill.gamma_multiply(alpha);
            visual.bg_stroke.color=visual.bg_stroke.color.gamma_multiply(0.45);
        }
    }
    let mut state=std::mem::take(&mut player.audio_mini);
    state.known_audio=true;
    let bounds=ui.available_rect_before_wrap().shrink(8.);
    let custom_text=floating::audio_text_color(ui.ctx());
    let color=ui.visuals().text_color();
    let locked=floating::controls_locked(ui.ctx());
    player.keyboard_seek=None;
    let loading=player.transport_loading();
    floating::set_audio_loading(ui.ctx(),loading);
    let waiting=player.episode_audio_waiting();
    if waiting {player.meter_trails=[0.0;2];}
    let title_height=34.;let controls_height=if locked{0.}else{64.};let progress_height=if locked{0.}else{20.};
    let content=egui::Rect::from_min_max(bounds.min+egui::vec2(0.,title_height),bounds.right_bottom()-egui::vec2(0.,controls_height+progress_height));
    let body=content;
    if body.height()>=48. {
    ui.scope_builder(egui::UiBuilder::new().max_rect(body.shrink(8.)),|ui|{
        ui.set_clip_rect(body.intersect(ui.clip_rect()));
        let previous=ui.visuals().override_text_color;
        if let Some(color)=custom_text {ui.visuals_mut().override_text_color=Some(color);}
        let shown=player.lyrics.show_compact(ui,player.position_now());
        ui.visuals_mut().override_text_color=previous;
        if !shown {
            let channels=player.info.as_ref().map_or(2,|info|info.channels);
            let mut peaks=[0.;2];
            if let Some(playback)=&player.playback{for (i,peak) in peaks.iter_mut().enumerate(){*peak=playback.control.audio_peaks[i].swap(0,Ordering::Relaxed) as f32/32768.;}}
            let wave=if channels==1{vec![vec![peaks[0].max(peaks[1])]]}else{vec![vec![peaks[0]],vec![peaks[1]]]};
            paint_level_meter_layout(ui,Some(&wave),0.,1.,&mut player.meter_trails,true);
        }
    });
    }else if let Some(playback)=&player.playback{
        for peak in playback.control.audio_peaks.iter(){peak.store(0,Ordering::Relaxed);}
    }
    if locked {
        player.cancel_episode_scrub();
        state.list_open=false;
        egui::Popup::close_id(ui.ctx(),ui.scope_id().with("mini_audio_track_popup"));
        player.audio_mini=state;
        if player.is_playing() && !waiting {ui.ctx().request_repaint_after(Duration::from_millis(30));}
        return;
    }
    let duration=player.transport_duration();
    let reconnect=player.episode_seek_pending();
    let fraction=reconnect && duration<=0.0;
    let mut position=if fraction {
        player.episode.drag_fraction.or(match player.episode.target {
            Some(EpisodeRetry::Fraction(value))=>Some(value),
            _=>player.episode.initial_fraction,
        }).unwrap_or(0.0)
    } else {
        player.seek_drag.map_or_else(||match player.episode.target {
            Some(EpisodeRetry::Seek(seconds))=>seconds,
            _=>player.position_now(),
        },|drag|drag.0)
    };
    let progress=egui::Rect::from_min_size(egui::pos2(bounds.left(),content.bottom()+2.),egui::vec2(bounds.width(),progress_height));
    ui.scope_builder(egui::UiBuilder::new().max_rect(progress),|ui|{
        ui.spacing_mut().slider_width=progress.width();
        let maximum=if fraction {1.0} else {duration.max(0.001)};
        let response=crate::theme::slider(ui,true,egui::Slider::new(&mut position,0.0..=maximum).show_value(false));
        if reconnect {
            if response.changed() || response.clicked() {
                if fraction {player.episode.drag_fraction=Some(position);}
                else {player.seek_drag=Some((position,true));}
            }
            if player.episode_scrubbing() && !ui.input(|input|input.pointer.primary_down()) {
                player.finish_episode_seek(ui.ctx(),position);
            }
        } else if response.changed(){player.playlist_seek(ui.ctx(),path,position);}
        response.on_hover_text(if fraction {format!("{:.1}%",position*100.0)} else {format!("{} / {}",time_seconds(position),time_seconds(duration))});
    });
    let y=bounds.bottom()-controls_height*0.5;
    let button=|ui:&mut egui::Ui,x:f32,icon:crate::icons::Icon,label:&str,size:f32|{
        let width=if matches!(icon,crate::icons::Icon::Previous|crate::icons::Icon::Next){64.}else{size};
        let rect=egui::Rect::from_center_size(egui::pos2(x,y),egui::vec2(width,size));
        let widget=egui::Button::new("");
        let widget=if matches!(icon,crate::icons::Icon::Play|crate::icons::Icon::Pause){widget.corner_radius(size*0.5)}else{widget};
        let response=ui.put(rect,widget);
        if loading && matches!(icon,crate::icons::Icon::Play|crate::icons::Icon::Pause) {
            floating::loading_ring(ui,rect);
        }
        crate::icons::paint(ui,icon,egui::Rect::from_center_size(rect.center(),egui::Vec2::splat(size*0.52)),color);response.on_hover_text(crate::localization::tr(label)).clicked()
    };
    let list_rect=egui::Rect::from_center_size(egui::pos2(bounds.left()+16.,y),egui::Vec2::splat(30.));
    let list_response=ui.put(list_rect,egui::Button::new(""));
    track_button(ui,list_response,&mut state);
    let volume_rect=egui::Rect::from_center_size(egui::pos2(bounds.right()-54.,y),egui::vec2(30.,30.));
    let previous_volume = (player.volume, player.remembered_volume);
    ui.scope_builder(egui::UiBuilder::new().max_rect(volume_rect),|ui|volume_control(ui,path,&mut player.volume,&mut player.remembered_volume,&mut player.volume_hover,None));
    if previous_volume != (player.volume, player.remembered_volume) {
        player.sync_output_volume();
    }
    let center=bounds.center().x;
    if button(ui,center-64.,crate::icons::Icon::Previous,"上一项",34.){player.playlist_previous=true;}
    if button(ui,center,if player.is_playing(){crate::icons::Icon::Pause}else{crate::icons::Icon::Play},if player.is_playing(){"暂停"}else{"播放"},54.){
        if player.is_playing(){player.pause();}else{player.play(ui.ctx(),path);}
    }
    if button(ui,center+64.,crate::icons::Icon::Next,"下一项",34.){player.playlist_next=true;}
    let mode_rect=egui::Rect::from_center_size(egui::pos2(bounds.left()+52.,y),egui::Vec2::splat(28.));
    let response=ui.put(mode_rect,egui::Button::new(""));
    mode_button(ui,response,&mut state);
    let return_rect=egui::Rect::from_center_size(egui::pos2(bounds.right()-16.,y),egui::vec2(28.,28.));
    ui.scope_builder(egui::UiBuilder::new().max_rect(return_rect),|ui|floating::return_button(ui));
    if player.is_playing() && !waiting {ui.ctx().request_repaint_after(Duration::from_millis(30));}
    player.audio_mini=state;
}

pub(super) fn track_button(ui:&mut egui::Ui, list_response:egui::Response, state:&mut State){
    let list_rect=list_response.rect;
    let color=ui.visuals().text_color();
    paint_track_list(ui,list_rect.shrink(6.),color);
    let popup=ui.id().with("mini_audio_track_popup");
    let just_open=list_response.clicked()&&!egui::Popup::is_id_open(ui.ctx(),popup);
    if list_response.clicked(){egui::Popup::toggle_id(ui.ctx(),popup);}
    state.list_open=egui::Popup::is_id_open(ui.ctx(),popup);
    let screen=ui.ctx().content_rect();
    let above=(list_rect.top()-screen.top()-8.).max(1.);let below=(screen.bottom()-list_rect.bottom()-8.).max(1.);
    let desired=(state.items.len() as f32*28.+12.).clamp(40.,320.);
    let upwards=above>=desired || (below<desired&&above>=below);
    let side=if upwards{crate::egui_compat::AboveOrBelow::Above}else{crate::egui_compat::AboveOrBelow::Below};
    crate::egui_compat::popup_above_or_below_widget(ui,popup,&list_response,side,egui::PopupCloseBehavior::CloseOnClickOutside,|ui|{
        let width=280.0_f32.min((screen.width()-24.).max(1.));ui.set_width(width);
        egui::ScrollArea::vertical().id_salt("mini_audio_tracks").max_height((if upwards{above}else{below}-12.).max(20.)).show(ui,|ui|{
            for (index,title) in &state.items {
                let row=ui.add_sized([width,26.],egui::Button::selectable(*index==state.current,title).wrap_mode(egui::TextWrapMode::Truncate));
                if just_open&&*index==state.current{row.scroll_to_me(Some(egui::Align::Center));}
                if row.clicked(){state.pick=Some(*index);ui.close();}
            }
        });
    });
    list_response.on_hover_text(crate::localization::tr("展开播放列表"));
}

pub(super) fn mode_button(ui:&mut egui::Ui, response:egui::Response, state:&mut State){
    let mode_rect=response.rect;
    let color=ui.visuals().text_color();
    paint_mode(ui,mode_rect.shrink(5.),state.mode,color);
    if response.on_hover_text(crate::localization::tr(["顺序播放","随机播放","单曲循环"][state.mode.min(2) as usize])).clicked(){state.mode=(state.mode+1)%3;state.mode_changed=true;}
}

fn paint_track_list(ui:&egui::Ui,rect:egui::Rect,color:egui::Color32){
    let dpi=ui.pixels_per_point();
    let pixels=(1.5*dpi).round().max(1.);
    let phase=if pixels as i32%2==0{0.}else{0.5};
    let snap=|v:f32|((v*dpi-phase).round()+phase)/dpi;
    let stroke=egui::Stroke::new(pixels/dpi,color);
    for row in [4.,9.,14.] {
        let y=snap(rect.top()+row);
        ui.painter().circle_filled(egui::pos2(snap(rect.left()+2.),y),stroke.width*0.8,color);
        ui.painter().line_segment([egui::pos2(snap(rect.left()+7.),y),egui::pos2(snap(rect.right()-1.),y)],stroke);
    }
}

fn paint_mode(ui:&egui::Ui,rect:egui::Rect,mode:u8,color:egui::Color32){
    let dpi=ui.pixels_per_point();let pixels=(1.5*dpi).round().max(1.);
    let phase=if pixels as i32%2==0{0.}else{0.5};
    let snap=|v:f32|((v*dpi-phase).round()+phase)/dpi;
    let p=ui.painter();let s=egui::Stroke::new(pixels/dpi,color);
    let point=|x:f32,y:f32|egui::pos2(snap(rect.left()+x*rect.width()/24.),snap(rect.top()+y*rect.height()/24.));
    let line=|points:&[(f32,f32)]|{p.add(egui::Shape::line(points.iter().map(|&(x,y)|point(x,y)).collect(),s));};
    if mode==1 {
        line(&[(2.,6.),(6.,6.),(17.,18.),(22.,18.)]);
        line(&[(2.,18.),(6.,18.),(9.,15.)]);
        line(&[(15.,9.),(18.,6.),(22.,6.)]);
        line(&[(19.,3.),(22.,6.),(19.,9.)]);line(&[(19.,15.),(22.,18.),(19.,21.)]);
    }else{
        line(&[(3.,10.),(3.,7.),(5.,5.),(21.,5.)]);
        line(&[(18.,2.),(21.,5.),(18.,8.)]);
        line(&[(21.,14.),(21.,17.),(19.,19.),(3.,19.)]);
        line(&[(6.,16.),(3.,19.),(6.,22.)]);
        if mode==2{p.text(rect.center(),egui::Align2::CENTER_CENTER,"1",egui::FontId::proportional(11.),color);}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimum_window_keeps_audio_controls_inside_with_track_popup(){
        for (width,height) in [(360.,140.),(460.,200.),(560.,300.)]{for open in [false,true]{
            let ctx=egui::Context::default();let mut player=Preview::default();
            player.audio_mini.list_open=open;player.audio_mini.items=vec![(0,"First".into()),(1,"Second".into())];
            let _=crate::egui_compat::run_headless(&ctx,egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(width,height))),..Default::default()},|ctx|{
                crate::egui_compat::CentralPanel::default().show(ctx,|ui|{
                    let bounds=ui.available_rect_before_wrap();
                    if open{egui::Popup::open_id(ui.ctx(),ui.id().with("mini_audio_track_popup"));}
                    render(&mut player,ui,Path::new("sample.mp3"));
                    assert!(ui.min_rect().right()<=bounds.right()+1.);
                    assert!(ui.min_rect().bottom()<=bounds.bottom()+1.);
                });
            });
            assert_eq!(player.audio_mini.list_open,open);
        }}
    }
}
