use super::*;
use crate::media_preview::EpisodeRetry;
use std::sync::Mutex;
mod song_cache;
pub(super) fn batch_setting(ctx:&egui::Context, path:&Path, threads:usize) -> Arc<std::sync::atomic::AtomicUsize> {
    let id = egui::Id::unique(("tvbox_batch_threads",path));
    ctx.data_mut(|data| {
        let value=data.get_temp_mut_or_default::<Arc<std::sync::atomic::AtomicUsize>>(id);
        value.store(threads.clamp(1,8),Ordering::Relaxed);
        value.clone()
    })
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    pub audio_mode:u8,
    pub enabled: bool,
    pub intro: f64,
    pub outro: f64,
    pub numbers: bool,
    pub line: usize,
    pub episode: usize,
    pub selected: bool,
    pub watched: bool,
    pub watched_line: usize,
    pub watched_episode: usize,
    pub watched_name: String,
    pub watched_position: f64,
    pub grouped_episodes: bool,
    pub selection_id: String,
    pub selection_source: String,
    pub watched_id: String,
    pub watched_source: String,
    #[serde(skip)]
    pub save_error: String,
    #[serde(skip)]
    pub favorite: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            audio_mode:0,
            enabled: false,
            intro: 0.0,
            outro: 0.0,
            numbers: true,
            line: 0,
            episode: 0,
            selected: false,
            watched: false,
            watched_line: 0,
            watched_episode: 0,
            watched_name: String::new(),
            watched_position: 0.0,
            grouped_episodes: false,
            selection_id: String::new(),selection_source: String::new(),
            watched_id: String::new(),watched_source: String::new(),
            save_error: String::new(),
            favorite: false,
        }
    }
}
pub(super) type SharedPreferences = Arc<Mutex<Preferences>>;
#[derive(Clone)]
pub(super) struct Change {
    pub project: PathBuf,
    pub key: String,
    pub preferences: SharedPreferences,
    pub played: Option<SavedMovie>,
    pub favorite: Option<(SavedMovie, bool)>,
}
pub(super) fn tab_key(project:&Path,key:&str)->PathBuf {
    use sha2::{Digest,Sha256};
    project.with_extension(format!("utvbox-{:x}.player",Sha256::digest(key.as_bytes())))
}
pub(super) fn key(site: &str, movie: &str) -> String {
    serde_json::to_string(&[site, movie]).unwrap()
}
fn queue(
    ctx: &egui::Context,
    project: &Path,
    key: &str,
    preferences: &SharedPreferences,
    played: Option<SavedMovie>,
) {
    ctx.data_mut(|d| {
        let id = egui::Id::new("tvbox_episode_changes");
        let mut changes = d.remove_temp::<Vec<Change>>(id).unwrap_or_default();
        let favorite = changes
            .iter()
            .find(|c| c.project == project && c.key == key)
            .and_then(|c| c.favorite.clone());
        let played = played.or_else(|| {
            changes
                .iter()
                .find(|c| c.project == project && c.key == key)
                .and_then(|c| c.played.clone())
        });
        changes.retain(|c| !(c.project == project && c.key == key));
        changes.push(Change {
            project: project.to_owned(),
            key: key.into(),
            preferences: preferences.clone(),
            played,
            favorite,
        });
        d.insert_temp(id, changes);
    });
}
pub(super) fn take_changes(ctx: &egui::Context) -> Vec<Change> {
    ctx.data_mut(|d| d.remove_temp::<Vec<Change>>(egui::Id::new("tvbox_episode_changes")))
        .unwrap_or_default()
}
fn read_preferences(preferences: &SharedPreferences) -> Preferences {
    preferences
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}
fn raw_lines(movie: &Movie) -> Vec<(String, Vec<(String, String)>)> {
    let flags: Vec<_> = movie.vod_play_from.split("$$$").collect();
    movie
        .vod_play_url
        .split("$$$")
        .enumerate()
        .filter_map(|(index, line)| {
            let episodes: Vec<_> = line
                .split('#')
                .filter(|v| !v.trim().is_empty())
                .take(2000)
                .map(|value| {
                    let (name, id) = value.split_once('$').unwrap_or((tr("播放"), value));
                    (name.to_owned(), id.to_owned())
                })
                .collect();
            (!episodes.is_empty()).then(|| {
                (
                    flags.get(index).copied().unwrap_or_default().to_owned(),
                    episodes,
                )
            })
        })
        .collect()
}
fn native_episode(id:&str)->Option<(String,usize)>{
    use base64::Engine;
    if id.len()>65536{return None;}
    let bytes=base64::engine::general_purpose::STANDARD.decode(id).ok()?;
    let value:Value=serde_json::from_slice(&bytes).ok()?;
    if value["vodPlayFrom"]!="duanju"{return None;}
    let text=value["playUrl"].as_str()?.strip_prefix("zijian_")?;
    let (series,episode)=text.split_once('_')?;
    if !(10..=24).contains(&series.len())||!series.bytes().all(|c|c.is_ascii_digit())||!episode.bytes().all(|c|c.is_ascii_digit()){return None;}
    let episode:usize=episode.parse().ok()?;
    (episode>0&&episode<=10000).then(||(series.to_owned(),episode))
}
fn projected_lines(movie:&Movie)->Vec<(usize,String,Vec<(String,String)>)>{
    let mut result=Vec::new();
    for (origin,(flag,entries)) in raw_lines(movie).into_iter().enumerate(){
        let parsed:Option<Vec<_>>=entries.iter().map(|(_,id)|native_episode(id)).collect();
        let Some(parsed)=parsed else{result.push((origin,flag,entries));continue;};
        let mut groups:Vec<(String,Vec<(String,String)>)>=Vec::new();
        for ((_,id),(series,number)) in entries.into_iter().zip(parsed){
            let index=groups.iter().position(|(key,_)|key==&series).unwrap_or_else(||{groups.push((series.clone(),Vec::new()));groups.len()-1});
            groups[index].1.push((number.to_string(),id));
        }
        let split=groups.len()>1;
        for (series,entries) in groups{result.push((origin,if split{format!("{flag} · {series} · {}",tr("共{0}集").replace("{0}",&entries.len().to_string()))}else{flag.clone()},entries));}
    }
    result
}
pub(super) fn lines(movie:&Movie)->Vec<(String,Vec<(String,String)>)>{
    projected_lines(movie).into_iter().map(|(_,name,entries)|(name,entries)).collect()
}
fn route_labels(movie:&Movie)->Vec<(String,Option<String>)>{
    let raw=raw_lines(movie);let projected=projected_lines(movie);
    projected.iter().map(|(origin,name,entries)|{
        if projected.iter().filter(|(other,_,_)|other==origin).count()>1{
            let flag=raw.get(*origin).map(|(flag,_)|flag.as_str()).filter(|flag|!flag.is_empty()).unwrap_or(tr("播放线路"));
            (format!("{flag}({})",entries.len()),entries.first().and_then(|(_,id)|native_episode(id)).map(|(series,_)|series))
        }else{(if name.is_empty(){tr("播放线路").to_owned()}else{name.clone()},None)}
    }).collect()
}
pub(super) fn migrate_preferences(movie:&Movie,preferences:&SharedPreferences){
    let raw=raw_lines(movie);let projected=projected_lines(movie);let mut prefs=preferences.lock().unwrap_or_else(|e|e.into_inner());
    let locate=|line:usize,episode:usize,id:&str,source:&str,legacy:bool|{
        if legacy{
            let (_,entries)=raw.get(line)?;let (_,id)=entries.get(episode)?;
            projected.iter().enumerate().find_map(|(index,(origin,_,entries))|(*origin==line).then(||entries.iter().position(|(_,value)|value==id).map(|episode|(index,episode))).flatten())
        }else{
            projected.iter().enumerate().filter(|(_,(_,name,_))|name==source).chain(projected.iter().enumerate())
                .find_map(|(line,(_,_,entries))|entries.iter().position(|(_,value)|!id.is_empty()&&value==id).map(|episode|(line,episode)))
        }
    };
    let legacy=!prefs.grouped_episodes;
    if let Some((line,episode))=locate(prefs.line,prefs.episode,&prefs.selection_id,&prefs.selection_source,legacy){
        prefs.line=line;prefs.episode=episode;prefs.selection_source=projected[line].1.clone();prefs.selection_id=projected[line].2[episode].1.clone();
    }
    if let Some((line,episode))=locate(prefs.watched_line,prefs.watched_episode,&prefs.watched_id,&prefs.watched_source,legacy){
        prefs.watched_line=line;prefs.watched_episode=episode;prefs.watched_source=projected[line].1.clone();prefs.watched_id=projected[line].2[episode].1.clone();
        if prefs.watched{prefs.watched_name=projected[line].2[episode].0.clone();}
    }
    prefs.grouped_episodes=true;
}
pub(super) fn resume_selection(movie: &Movie, preferences: &SharedPreferences) -> Option<(usize,usize)> {
    migrate_preferences(movie,preferences);
    let prefs=read_preferences(preferences);let lines=lines(movie);
    if prefs.watched&&!prefs.watched_id.is_empty()&&!lines.get(prefs.watched_line).and_then(|(_,entries)|entries.get(prefs.watched_episode)).is_some_and(|(_,id)|id==&prefs.watched_id){return None;}
    let line=if prefs.watched {prefs.watched_line} else {prefs.line};
    let episode=if prefs.watched {prefs.watched_episode} else {prefs.episode};
    let line=if lines.get(line).is_some_and(|(_,entries)| !entries.is_empty()){line}else{lines.iter().position(|(_,entries)|!entries.is_empty())?};
    Some((line,episode.min(lines[line].1.len()-1)))
}

pub(super) fn episode_number(name: &str, index: usize) -> usize {
    static PATTERNS: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    let patterns = PATTERNS.get_or_init(|| {
        [
            r"第\s*0*(\d{1,5})\s*[集话話期]",
            r"^[【\[]\s*0*(\d{1,5})\s*[】\]]",
            r"(?i)^(?:S\d{1,3}E|EP?)[\s._-]*0*(\d{1,5})(?:\D|$)",
            r"^0*(\d{1,5})(?:[xX])?(?:\.(?:mp4|mkv|avi|ts|m4v)|\s+(?:4[Kk]|1080|720))",
            r"^\s*0*(\d{1,5})\s*$",
        ]
        .into_iter()
        .map(|pattern| regex::Regex::new(pattern).unwrap())
        .collect()
    });
    static SIZE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let name = SIZE
        .get_or_init(|| regex::Regex::new(r"(?i)^\s*\[[^\]]*(?:GB|MB|GiB|MiB)[^\]]*\]\s*").unwrap())
        .replace(name, "");
    patterns
        .iter()
        .find_map(|pattern| {
            pattern
                .captures(name.trim())
                .and_then(|captures| captures[1].parse().ok())
        })
        .unwrap_or(index + 1)
}
pub(super) fn history_label(name: &str, index: usize) -> String {
    tr("第{0}集").replace("{0}", &episode_number(name, index).to_string())
}
fn matching_episode(entries:&[(String,String)],previous:&[(String,String)],episode:usize)->Option<usize>{
    if previous.get(episode).and_then(|(_,id)|native_episode(id)).is_some()&&entries.first().and_then(|(_,id)|native_episode(id)).is_none()&&entries.len()!=previous.len(){return None;}
    if let (Some((left,_)),Some((right,_)))=(previous.get(episode).and_then(|(_,id)|native_episode(id)),entries.first().and_then(|(_,id)|native_episode(id))){if left!=right{return None;}}
    let (name,_)=previous.get(episode)?;
    let number=episode_number(name,episode);
    entries.iter().enumerate().position(|(index,(name,_))|episode_number(name,index)==number)
}
// Fixed-height selector with page-scroll arrows; scrolling never changes selection.
fn compact_selector(ui:&mut egui::Ui,salt:&str,items:&[(String,Option<String>)],selected:&mut usize) {
    let id=ui.id().with(salt);
    let (offset,_maximum,viewport)=ui.ctx().data(|data|data.get_temp::<(f32,f32,f32)>(id)).unwrap_or_default();
    let reveal=ui.ctx().data(|data|data.get_temp::<usize>(id.with("selected")))!=Some(*selected);
    let mut requested=ui.ctx().data_mut(|data|data.remove_temp::<f32>(id.with("scroll")));
    let arrow=|ui:&mut egui::Ui,right:bool,enabled:bool| {
        let response=ui.add_enabled(enabled,egui::Button::new("").min_size(egui::vec2(20.0,24.0)));
        crate::icons::paint(ui,if right{crate::icons::Icon::ChevronRight}else{crate::icons::Icon::ChevronLeft},response.rect.shrink(5.0),ui.visuals().text_color().gamma_multiply(if enabled {1.0}else{0.35}));
        response.on_hover_text(tr(if right{"下一页"}else{"上一页"})).clicked()
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x=4.0;
        let width=(ui.available_width()-48.0).max(1.0);
        if arrow(ui,false,offset>0.5){requested=Some((offset-viewport*0.8).max(0.0));}
        let mut area=egui::ScrollArea::horizontal().id_salt(salt)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false,true]).max_width(width).max_height(24.0);
        if let Some(offset)=requested {area=area.horizontal_scroll_offset(offset);}
        let output=area.show(ui,|ui| {
            ui.style_mut().wrap_mode=Some(egui::TextWrapMode::Extend);
            ui.horizontal(|ui| {
                for (index,(label,tooltip)) in items.iter().enumerate(){
                    let response=ui.selectable_label(*selected==index,label);
                    let response=response.on_hover_text(tooltip.as_deref().unwrap_or(label));
                    if reveal&&*selected==index {response.scroll_to_me(Some(egui::Align::Center));}
                    if response.clicked(){*selected=index;}
                }
            });
        });
        let maximum=(output.content_size.x-output.inner_rect.width()).max(0.0);
        let offset=output.state.offset().x;
        if arrow(ui,true,offset<maximum-0.5){
            let target=(offset+output.inner_rect.width()*0.8).min(maximum);
            ui.ctx().data_mut(|data|data.insert_temp(id.with("scroll"),target));ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|data|{data.insert_temp(id,(offset,maximum,output.inner_rect.width()));});
    });
    ui.ctx().data_mut(|data|data.insert_temp(id.with("selected"),*selected));
}
pub(super) fn picker(
    ui: &mut egui::Ui,
    movie: &Movie,
    preferences: &SharedPreferences,
    line: &mut usize,
    range: &mut usize,
    busy: bool,
    inline: bool,
    compact: bool,
) -> Option<(usize, usize)> {
    migrate_preferences(movie,preferences);
    let lines = lines(movie);
    if lines.is_empty() {
        ui.weak(tr("未找到播放剧集"));
        return None;
    }
    *line = (*line).min(lines.len() - 1);
    let settings = read_preferences(preferences);
    let old_line = *line;

    let labels=route_labels(movie);
    let mut route_buttons=|ui:&mut egui::Ui|{
ui.horizontal_wrapped(|ui| {
            for (index, (label, native_id)) in labels.iter().enumerate() {
                let response=ui.selectable_label(*line==index,label);
                let response=if let Some(id)=native_id{response.on_hover_text(id)}else{response};
                if response.clicked(){
                    *line = index;
                }
            }
        });
    };
    if compact {
        compact_selector(ui,"compact_playback_lines",&labels,line);
    }else if !inline {
        let row=(ui.text_style_height(&egui::TextStyle::Button)+2.0*ui.spacing().button_padding.y).max(ui.spacing().interact_size.y);
        let height=3.0*row+2.0*ui.spacing().item_spacing.y;
        egui::ScrollArea::vertical().id_salt("playback_lines_three_rows").max_height(height).auto_shrink([false,true]).show(ui,|ui|route_buttons(ui));
    }else{route_buttons(ui);}
    let entries=&lines[*line].1;
    let selected_episode=if settings.selected {
        if settings.line==*line{Some(settings.episode).filter(|index|*index<entries.len())}
        else{lines.get(settings.line).and_then(|(_,previous)|matching_episode(entries,previous,settings.episode))}
    }else{None};
    if *line!=old_line{*range=selected_episode.map_or(0,|index|index/40);}
    *range = (*range).min(entries.len().saturating_sub(1) / 40);
    if entries.len() > 40 && !inline {
        let mut groups=|ui:&mut egui::Ui|{
            for part in 0..entries.len().div_ceil(40) {
                let start = part * 40;
                let end = (start + 40).min(entries.len()) - 1;
                let label = format!(
                    "{}–{}",
                    episode_number(&entries[start].0, start),
                    episode_number(&entries[end].0, end)
                );
                ui.selectable_value(range, part, label);
            }
        };
        if compact{
            let labels=(0..entries.len().div_ceil(40)).map(|part|{
                let start=part*40;let end=(start+40).min(entries.len())-1;
                (format!("{}–{}",episode_number(&entries[start].0,start),episode_number(&entries[end].0,end)),None)
            }).collect::<Vec<_>>();
            compact_selector(ui,"compact_episode_ranges",&labels,range);
        }else{
            let row=(ui.text_style_height(&egui::TextStyle::Button)+2.0*ui.spacing().button_padding.y).max(ui.spacing().interact_size.y);
        let height=3.0*row+2.0*ui.spacing().item_spacing.y;
            egui::ScrollArea::vertical().id_salt("episode_ranges_three_rows").max_height(height).auto_shrink([false,true]).show(ui,|ui|{ui.horizontal_wrapped(|ui|groups(ui));});
        }
    }
    let start = if entries.len() > 40 && !inline {
        *range * 40
    } else {
        0
    };
    let end = if inline {
        entries.len()
    } else {
        (start + 40).min(entries.len())
    };
    let mut chosen = None;
    let columns = ((ui.available_width()+4.0) / 54.0).floor().max(1.0) as usize;
    let mut render = |ui: &mut egui::Ui| {
        if compact || (entries.len() > 1 && settings.numbers) {
            egui::Grid::new(ui.id().with("episode_grid"))
                .spacing([4.0, 4.0])
                .show(ui, |ui| {
                    for (offset, (name, _)) in entries[start..end].iter().enumerate() {
                        let index = start + offset;
                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(episode_number(name, index).to_string())
                                    .selected(
                                        selected_episode==Some(index),
                                    )
                                    .min_size(egui::vec2(50.0, 44.0)),
                            )
                            .on_hover_text(name)
                            .clicked()
                        {
                            chosen = Some((*line, index));
                        }
                        if (offset + 1) % columns == 0 {
                            ui.end_row();
                        }
                    }
                });
        } else {
            let available = ui.available_width().max(1.0);
            let columns = ((available + 4.0) / 404.0).ceil().max(1.0) as usize;
            let width = ((available - 4.0 * (columns - 1) as f32) / columns as f32).max(1.0);
            egui::Grid::new(ui.id().with("episode_names_grid"))
                .spacing([4.0, 4.0])
                .min_col_width(width)
                .max_col_width(width)
                .show(ui, |ui| {
                    for (offset, (name, _)) in entries[start..end].iter().enumerate() {
                        let index = start + offset;
                        let response = ui.add_enabled_ui(!busy, |ui| {
                            ui.add_sized([width, 30.0], egui::Button::new(name).truncate().selected(
                                selected_episode==Some(index),
                            ))
                        }).inner;
                        if response.on_hover_text(name).clicked() {
                            chosen = Some((*line, index));
                        }
                        if (offset + 1) % columns == 0 { ui.end_row(); }
                    }
                });
        }
    };
    if inline {
        render(ui);
    } else {
        egui::ScrollArea::vertical()
            .id_salt(ui.id().with("episode_grid_scroll"))
            .max_height(ui.available_height().max(if compact{1.0}else{40.0}))
            .auto_shrink([false, false])
            .show(ui, render);
    }
    chosen
}
pub(super) fn settings_height(width: f32) -> f32 {
    if width >= 850.0 {
        36.0
    } else if width >= 450.0 {
        72.0
    } else {
        150.0
    }
}
pub(super) fn settings_ui(
    ui: &mut egui::Ui,
    project: &Path,
    key: &str,
    preferences: &SharedPreferences,
    position: Option<f64>,
    duration: Option<f64>,
) {
    settings_ui_impl(ui, project, key, preferences, position, duration, true);
}
fn settings_ui_impl(
    ui: &mut egui::Ui,
    project: &Path,
    key: &str,
    preferences: &SharedPreferences,
    position: Option<f64>,
    duration: Option<f64>,
    show_mode: bool,
) {
    let mut settings = read_preferences(preferences);
    let mut changed = false;
    let narrow = !show_mode || ui.available_width() < 500.0;
    if narrow {
        if show_mode {
            ui.horizontal(|ui| {
                ui.label(tr("显示方式"));
                changed |= ui
                    .selectable_value(&mut settings.numbers, true, tr("编号"))
                    .changed();
                changed |= ui
                    .selectable_value(&mut settings.numbers, false, tr("名称"))
                    .changed();
            });
        }
        ui.horizontal(|ui| {
            changed |= ui
                .checkbox(&mut settings.enabled, tr("跳过片头片尾"))
                .changed();
            if ui.button(tr("重置")).clicked() {
                settings.intro = 0.0;
                settings.outro = 0.0;
                changed = true;
            }
        });
        ui.add_enabled_ui(settings.enabled, |ui| {
            changed |= skip_seconds_ui(ui, &mut settings.intro, "跳过片头", "片头", position);
            changed |= skip_seconds_ui(
                ui,
                &mut settings.outro,
                "跳过片尾",
                "片尾",
                position.zip(duration).map(|(p, d)| (d - p).max(0.0)),
            );
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.horizontal(|ui| {
                ui.label(tr("显示方式"));
                changed |= ui
                    .selectable_value(&mut settings.numbers, true, tr("编号"))
                    .changed();
                changed |= ui
                    .selectable_value(&mut settings.numbers, false, tr("名称"))
                    .changed();
            });
            changed |= ui
                .checkbox(&mut settings.enabled, tr("跳过片头片尾"))
                .changed();
            ui.add_enabled_ui(settings.enabled, |ui| {
                changed |= skip_seconds_ui(ui, &mut settings.intro, "跳过片头", "片头", position);
            });
            ui.add_enabled_ui(settings.enabled, |ui| {
                changed |= skip_seconds_ui(
                    ui,
                    &mut settings.outro,
                    "跳过片尾",
                    "片尾",
                    position.zip(duration).map(|(p, d)| (d - p).max(0.0)),
                );
            });
            if ui.button(tr("重置")).clicked() {
                settings.intro = 0.0;
                settings.outro = 0.0;
                changed = true;
            }
        });
    }
    if !settings.save_error.is_empty() {
        ui.colored_label(ui.visuals().error_fg_color, &settings.save_error);
    }
    if changed {
        settings.intro = finite_seconds(settings.intro);
        settings.outro = finite_seconds(settings.outro);
        *preferences.lock().unwrap_or_else(|e| e.into_inner()) = settings;
        queue(ui.ctx(), project, key, preferences, None);
    }
}
fn skip_seconds_ui(
    ui: &mut egui::Ui,
    seconds: &mut f64,
    label: &str,
    button: &str,
    fill: Option<f64>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(tr(label));
        changed |= ui
            .add_sized(
                [60.0, ui.spacing().interact_size.y],
                egui::DragValue::new(seconds)
                    .range(0.0..=86400.0)
                    .speed(0.5)
                    .suffix(" s"),
            )
            .changed();
        if ui
            .add_enabled(fill.is_some(), egui::Button::new(tr(button)))
            .on_hover_text(tr(if button == "片头" {
                "使用当前播放时间设置片头"
            } else {
                "使用当前播放时间设置片尾"
            }))
            .clicked()
        {
            *seconds = fill.unwrap_or(0.0);
            changed = true;
        }
    });
    changed
}
fn finite_seconds(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 86400.0)
    } else {
        0.0
    }
}
#[derive(Debug, PartialEq)]
enum Advance {
    Wait,
    Intro(f64),
    Next,
    Invalid,
}
fn advance(
    settings: &Preferences,
    duration: Option<f64>,
    position: f64,
    playing: bool,
    ended: bool,
) -> Advance {
    if !settings.enabled {
        return if ended { Advance::Next } else { Advance::Wait };
    }
    let Some(duration) = duration.filter(|v| v.is_finite() && *v > 0.0) else {
        return if ended { Advance::Next } else { Advance::Wait };
    };
    if !settings.intro.is_finite()
        || !settings.outro.is_finite()
        || settings.intro < 0.0
        || settings.outro < 0.0
        || settings.intro + settings.outro >= duration
    {
        return Advance::Invalid;
    }
    if ended || settings.outro > 0.0 && playing && position >= duration - settings.outro {
        return Advance::Next;
    }
    if playing && position < settings.intro {
        return Advance::Intro(settings.intro);
    }
    Advance::Wait
}

#[derive(Default)]
struct RefreshBudget {anchor:Option<f64>,attempts:u8,next:Option<std::time::Instant>}
impl RefreshBudget {
    fn allow_at(&mut self,position:f64,now:std::time::Instant)->bool {
        if self.anchor.is_none_or(|anchor|(position-anchor).abs()>5.0){*self=Self{anchor:Some(position),..Default::default()};}
        if self.attempts>=3 || self.next.is_some_and(|next|now<next){return false;}
        self.attempts+=1;self.next=Some(now+std::time::Duration::from_millis(500*self.attempts as u64));true
    }
}
pub(super) fn auto_switch_setting(ctx:&egui::Context,project:&Path,enabled:bool)->Arc<AtomicBool>{
    let id=egui::Id::new(("tvbox_auto_switch_lines",project));
    ctx.data_mut(|data|{
        let setting=data.get_temp::<Arc<AtomicBool>>(id).unwrap_or_else(||Arc::new(AtomicBool::new(enabled)));
        setting.store(enabled,Ordering::Relaxed);data.insert_temp(id,setting.clone());setting
    })
}
fn matching_auto_episode(entries:&[(String,String)],previous:&[(String,String)],episode:usize)->Option<usize>{
    if previous.get(episode).and_then(|(_,id)|native_episode(id)).is_some()&&entries.first().and_then(|(_,id)|native_episode(id)).is_none()&&entries.len()!=previous.len(){return None;}
    if let (Some((left,_)),Some((right,_)))=(previous.get(episode).and_then(|(_,id)|native_episode(id)),entries.first().and_then(|(_,id)|native_episode(id))){if left!=right{return None;}}
    let (name,_)=previous.get(episode)?;
    if !name.trim().is_empty()&&previous.iter().filter(|(other,_)|other.trim()==name.trim()).count()==1 {
        let matches:Vec<_>=entries.iter().enumerate().filter(|(_, (other,_))|other.trim()==name.trim()).map(|(index,_)|index).take(2).collect();
        if matches.len()==1{return Some(matches[0]);}
    }
    let sentinel=usize::MAX;
    let number=episode_number(name,sentinel-1);
    if number!=sentinel{
        let matches:Vec<_>=entries.iter().enumerate().filter(|(_, (name,_))|episode_number(name,sentinel-1)==number).map(|(index,_)|index).take(2).collect();
        return (matches.len()==1).then(||matches[0]);
    }
    (entries.len()==1&&previous.len()==1).then_some(0)
}
fn next_auto_line(movie:&Movie,line:usize,episode:usize,tried:&HashSet<usize>)->Option<(usize,usize)>{
    let sources=lines(movie);let (_,previous)=sources.get(line)?;
    for offset in 1..sources.len(){
        let index=(line+offset)%sources.len();
        if tried.contains(&index){continue;}
        if let Some(episode)=matching_auto_episode(&sources[index].1,previous,episode){return Some((index,episode));}
    }
    None
}

// A resolver can also exit without sending a result. Wake the UI after the sender
// has been dropped so poll() can observe disconnection without a periodic timer.
struct ResolutionWake(egui::Context, PathBuf);
impl Drop for ResolutionWake {
    fn drop(&mut self) {
        use crate::media_preview::floating;
        // The player may have changed windows during the request.
        let viewport=if floating::contains(&self.0,&self.1){floating::viewport_for(&self.1)}else{egui::ViewportId::ROOT};
        self.0.request_repaint_of(viewport);
    }
}

#[derive(Clone,Copy,PartialEq)]
enum EpisodeStep { Previous, Next, Ended }

pub(crate) struct Player {
    pub(super) batch_threads:Arc<std::sync::atomic::AtomicUsize>,
    song_line: Option<(usize, bool)>,
    audio_shuffle:Vec<usize>,
    audio_random:u64,
    project: PathBuf,
    key: String,
    site: Site,
    site_index: usize,
    initialize_on_play: bool,
    movie: Movie,
    preferences: SharedPreferences,
    line: usize,
    episode: usize,
    panel_line: usize,
    panel_range: usize,
    panel_open: bool,
    compact_open: bool,
    panel_width: f32,
    panel_height_ratio: f32,
    arrow_last_motion: Option<f64>,
    finished: bool,
    pending: Option<(
        mpsc::Receiver<Result<crate::network_video::Source, String>>,
        usize,
        usize,
    )>,
    error: String,
    history_recorded: bool,
    resume_after_reload: Option<(f64, bool)>,
    initial_resume: Option<f64>,
    initial_fraction: Option<f64>,
    // While a different episode resolves the preview still belongs to the old one.
    different_episode: bool,
    automatic_refresh: RefreshBudget,
    last_playing: bool,
    paused_since: Option<std::time::Instant>,
    refreshed_position: Option<f64>,
    resolve_cancel: Arc<AtomicBool>,
    auto_switch:Arc<AtomicBool>,
    auto_switch_pending:bool,
    fallback_tried:HashSet<usize>,
    fallback_refreshed:HashSet<usize>,
    fallback_exhausted:bool,
    resolution_failed:Option<(usize,usize)>,
    failed_resume:Option<(f64,bool)>,
    auto_switch_failure:Option<(usize,usize,String)>,
}
impl super::Projects {
    pub(crate) fn sync_player_site(&self, ctx: &egui::Context, player: &mut Player) {
        let Some(Ok(project)) = self.open.get(&player.project) else { return; };
        player.follow_sites(ctx, &project.sites, &project.initialized);
    }
}
impl Player {
    pub(super) fn new(
        project: &Path,
        site: Site,
        movie: Movie,
        preferences: SharedPreferences,
        line: usize,
        episode: usize,
    ) -> Self {
        migrate_preferences(&movie,&preferences);
        if let Ok((doc, _)) = read(project) {
            preferences
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .favorite = doc
                .favorites
                .iter()
                .any(|entry| entry.site == site.key && entry.movie.vod_id == movie.vod_id);
        }
        Self {
            audio_shuffle:Vec::new(),
            song_line: None,
            batch_threads:Arc::new(std::sync::atomic::AtomicUsize::new(default_batch_threads())),
            audio_random:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos() as u64,
            project: project.to_owned(),
            key: key(&site.key, &movie.vod_id),
            site,
            site_index: 0,
            initialize_on_play: false,
            movie,
            preferences,
            line,
            episode,
            panel_line: line,
            panel_range: episode / 40,
            panel_open: true,
            compact_open: false,
            panel_width: 212.0,
            panel_height_ratio: 0.5,
            arrow_last_motion: None,
            finished: false,
            pending: None,
            error: String::new(),
            history_recorded: false,
            resume_after_reload: None,
            initial_resume: None,
            initial_fraction: None,
            different_episode: false,
            automatic_refresh: Default::default(),
            last_playing: true,
            paused_since: None,
            refreshed_position: None,
            resolve_cancel: Arc::new(AtomicBool::new(false)),
            auto_switch:Arc::new(AtomicBool::new(true)),auto_switch_pending:false,
            fallback_tried:HashSet::new(),fallback_refreshed:HashSet::new(),fallback_exhausted:false,resolution_failed:None,failed_resume:None,auto_switch_failure:None,
        }
    }
    pub(super) fn restore_saved_position(&mut self) {
        let prefs=read_preferences(&self.preferences);
        if prefs.watched && prefs.watched_line==self.line && prefs.watched_episode==self.episode {
            self.initial_resume=Some(finite_seconds(prefs.watched_position));
        }
    }
    pub(super) fn set_auto_switch(&mut self,setting:Arc<AtomicBool>){self.auto_switch=setting;}
    pub(crate) fn take_initial_resume(&mut self)->Option<f64>{
        if self.pending.is_some()||self.resolution_failed.is_some(){return None;}
        self.initial_resume.take()
    }
    pub(crate) fn take_initial_fraction(&mut self)->Option<f64>{
        if self.pending.is_some()||self.resolution_failed.is_some(){return None;}
        self.initial_fraction.take()
    }
    pub(crate) fn lease(&self)->Option<ServiceLease>{self.site.lease.clone()}
    fn follow_sites(&mut self, ctx: &egui::Context, sites: &[Site], initialized: &HashSet<String>) {
        // The active list can be reordered or filtered independently of the open player.
        let matches = |site: &Site| site.key == self.site.key
            && site.subscription == self.site.subscription
            && site.source_url == self.site.source_url
            && site.kind == self.site.kind;
        if !sites.get(self.site_index).is_some_and(matches) {
            let Some(index) = sites.iter().position(matches) else { return; };
            self.site_index = index;
        }
        let next = &sites[self.site_index];
        let changed = match (&self.site.lease, &next.lease) {
            (Some(old), Some(new)) => !Arc::ptr_eq(&old._inner, &new._inner),
            (Some(_), None) => false,
            (None, Some(_)) => true,
            (None, None) => self.site.api != next.api,
        };
        if !changed { return; }

        // The network tab still owns the current stream's lease. Use the new
        // endpoint for resolution without interrupting a healthy decoder.
        self.site = next.clone();
        self.initialize_on_play = next.kind == SiteKind::CatPaw && !initialized.contains(&next.key);
        self.automatic_refresh = Default::default();
        self.fallback_tried.clear();
        self.fallback_refreshed.clear();
        self.fallback_exhausted = false;
        if self.auto_switch_pending && !self.auto_switch.load(Ordering::Relaxed) {
            return; // poll will cancel the disabled automatic selection.
        }
        if let Some((_, line, episode)) = self.pending.take() {
            // Drop even an already queued result from the former service.
            self.resolve_cancel.store(true, Ordering::Relaxed);
            self.request(ctx, line, episode);
        } else if let Some((line, episode)) = self.resolution_failed {
            self.resume_after_reload = self.failed_resume.take();
            self.request(ctx, line, episode);
        }
    }
    pub(crate) fn tab_key(&self) -> PathBuf {tab_key(&self.project,&self.key)}
    pub(super) fn ready(&mut self, ctx: &egui::Context) {
        {
            let mut prefs = self.preferences.lock().unwrap_or_else(|e| e.into_inner());
            prefs.line = self.line;
            prefs.episode = self.episode;
            prefs.selected = true;
            if let Some((source,entries))=lines(&self.movie).get(self.line){
                prefs.selection_source=source.clone();prefs.selection_id=entries.get(self.episode).map(|(_,id)|id.clone()).unwrap_or_default();
            }
            prefs.grouped_episodes=true;
        }
        queue(ctx, &self.project, &self.key, &self.preferences, None);
    }
    pub(super) fn start_resolution(&mut self,ctx:&egui::Context){self.request(ctx,self.line,self.episode);}
    fn cancel_pending_selection(&mut self){
        self.resolve_cancel.store(true,Ordering::Relaxed);self.pending=None;self.auto_switch_pending=false;
    }
    fn control_selection(&self)->(usize,usize){
        self.pending.as_ref().map(|(_,line,episode)|(*line,*episode))
            .or(self.resolution_failed).unwrap_or((self.line,self.episode))
    }
    fn resolution_target(&self)->Option<EpisodeRetry>{
        self.initial_fraction.map(EpisodeRetry::Fraction)
            .or_else(||self.resume_after_reload.or(self.failed_resume).map(|(seconds,_)|EpisodeRetry::Seek(seconds)))
            .or_else(||self.initial_resume.map(EpisodeRetry::Seek))
    }
    fn recovery_resume(&self,preview:&crate::media_preview::Preview)->Option<(f64,bool)>{
        self.resume_after_reload.or(self.failed_resume)
            .or_else(||self.initial_resume.map(|position|(position,true)))
            .or_else(||(!self.different_episode).then(||(finite_seconds(preview.playlist_position()),self.last_playing)))
    }
    fn reset_manual_recovery(&mut self){
        self.fallback_tried.clear();self.fallback_refreshed.clear();self.fallback_exhausted=false;self.failed_resume=None;self.auto_switch_failure=None;
        self.automatic_refresh=Default::default();
        self.auto_switch_pending=false;
        self.last_playing=true;
        self.paused_since=None;
    }
    fn retry_episode(&mut self,ctx:&egui::Context,preview:&crate::media_preview::Preview,retry:EpisodeRetry){
        let (line,episode)=self.control_selection();
        let seconds=match retry {
            EpisodeRetry::Resume=>self.recovery_resume(preview).map(|(position,_)|position),
            EpisodeRetry::Seek(seconds)=>{
                self.initial_fraction=None;
                Some(finite_seconds(seconds))
            }
            EpisodeRetry::Fraction(fraction)=>{
                self.initial_fraction=Some(if fraction.is_finite(){fraction.clamp(0.0,1.0)}else{0.0});
                Some(0.0)
            }
        };
        self.initial_resume=None;
        self.reset_manual_recovery();
        self.resume_after_reload=seconds.map(|position|(position,true));
        // Reuse the in-flight lookup. It resolves a URL independently of the seek target.
        if self.pending.is_none(){self.request(ctx,line,episode);}
        ctx.request_repaint();
    }
    fn request_selected(&mut self, ctx: &egui::Context, line: usize, episode: usize, preview: Option<&crate::media_preview::Preview>) {
        let sources=lines(&self.movie);
        let Some((_,entries))=sources.get(line) else{return;};
        if episode>=entries.len(){
            if self.pending.is_none() && self.resolution_failed.is_none(){self.error=tr("已是最后一集").into();}
            return;
        }
        // Only a route change for the same episode can inherit a seek. Navigation,
        // including audio repeat, starts with a fresh timeline.
        let (current,index)=self.control_selection();
        let same=preview.is_some() && if line==current {episode==index} else {
            sources.get(current).is_some_and(|(_,previous)|matching_episode(entries,previous,index)==Some(episode))
        };
        self.resume_after_reload=if same {
            preview.and_then(|preview|self.recovery_resume(preview)).map(|(position,_)|(position,true))
        }else{
            self.different_episode=true;
            self.initial_fraction=None;
            None
        };
        self.initial_resume=None;
        self.cancel_pending_selection();
        self.reset_manual_recovery();
        self.request(ctx, line, episode);
        ctx.request_repaint();
    }
    fn request(&mut self, ctx: &egui::Context, line: usize, episode: usize) {
        if self.pending.is_some() {
            return;
        }
        let lines = lines(&self.movie);
        let Some((flag, entries)) = lines.get(line) else {
            return;
        };
        let Some((name, id)) = entries.get(episode) else {
            self.error = tr("已是最后一集").into();
            return;
        };
        let origin=projected_lines(&self.movie).get(line).map(|(origin,_,_)|*origin).unwrap_or(line);
        let source_flag=raw_lines(&self.movie).get(origin).map(|(flag,_)|flag.clone()).unwrap_or_else(||flag.clone());
        let body = json!({"flag":source_flag,"id":id,"vipFlags":[]});
        let mut resolve_body=body.clone();
        resolve_body["_utvbox_movie"]=super::parser::movie_context(&self.movie,entries,id);
        let site = self.site.clone();
        let initialize = self.initialize_on_play;
        let title = format!("{} · {}", self.movie.vod_name, name);
        let (tx, rx) = mpsc::channel();
        let wake = ResolutionWake(ctx.clone(),self.tab_key());
        self.error.clear();
        self.resolution_failed=None;
        self.pending = Some((rx, line, episode));
        self.resolve_cancel.store(true,Ordering::Relaxed);
        self.resolve_cancel=Arc::new(AtomicBool::new(false));let cancel=self.resolve_cancel.clone();
        std::thread::spawn(move || {
            let _wake = wake;
            let sender = tx;
            let ready = if initialize { site.initialize(25) } else { Ok(()) };
            if cancel.load(Ordering::Relaxed) { return; }
            let result = ready.and_then(|()| site.request("play", &body,25))
                .and_then(|value| super::parser::resolve(&site,&resolve_body,value,&cancel))
                .and_then(|value| super::playback_source(&value, title));
            let _ = sender.send(result);
        });
    }
    pub(crate) fn poll(&mut self, ctx: &egui::Context) -> Option<(crate::network_video::Source, Option<(f64, bool)>)> {
        if self.auto_switch_pending&&!self.auto_switch.load(Ordering::Relaxed){
            self.cancel_pending_selection();self.resume_after_reload=None;
            if let Some((line,episode,error))=self.auto_switch_failure.take(){self.resolution_failed=Some((line,episode));self.error=error;}
            return None;
        }
        let Some((rx, line, episode)) = &self.pending else {
            return None;
        };
        let (line, episode) = (*line, *episode);
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(_) => Err(tr("影视后台任务意外结束").into()),
        };
        self.pending = None;
        self.auto_switch_pending=false;
        match result {
            Ok(source) => {
                self.initialize_on_play = false;
                self.failed_resume=None;
                self.auto_switch_failure=None;
                let changed_line=self.line!=line;
                let changed_selection=changed_line||self.episode!=episode;
                self.line = line;
                self.episode = episode;
                if changed_selection {
                    self.panel_line = line;
                    self.panel_range = episode / 40;
                }
                self.finished = false;
                let mut resume = self.resume_after_reload.take();
                if self.different_episode {
                    // A None resume makes the viewer discard the previous episode's
                    // metadata and frame. Apply any new target to its fresh preview.
                    self.different_episode=false;
                    self.initial_resume=resume.take().map(|(position,_)|position).filter(|_|self.initial_fraction.is_none());
                }
                self.refreshed_position=resume.map(|(position,_)|position);
                if changed_selection{self.history_recorded=false;}
                if resume.is_none() { self.history_recorded = false;  self.automatic_refresh=Default::default(); }
                self.ready(ctx);
                Some((source, resume))
            }
            Err(error) => {
                self.failed_resume=self.resume_after_reload.take();
                self.error = error;
                self.resolution_failed=Some((line,episode));
                // The tab header is laid out before render passes this error to the preview.
                ctx.request_repaint();
                None
            }
        }
    }
    fn panel(&mut self, ui: &mut egui::Ui, preview: &crate::media_preview::Preview) {
        if crate::media_preview::floating::is_window(ui.ctx()) && !crate::media_preview::is_fullscreen(ui.ctx()) {
            if let Some((line,episode))=picker(ui,&self.movie,&self.preferences,&mut self.panel_line,&mut self.panel_range,false,false,true) {
                self.request_selected(ui.ctx(),line,episode,Some(preview));
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong(&self.movie.vod_name);
            let favorite = read_preferences(&self.preferences).favorite;
            let color = if favorite {
                egui::Color32::from_rgb(230, 75, 75)
            } else {
                egui::Color32::from_rgb(40, 175, 90)
            };
            if ui
                .button(
                    egui::RichText::new(tr(if favorite {
                        "取消收藏"
                    } else {
                        "收藏"
                    }))
                    .color(color),
                )
                .clicked()
            {
                self.preferences
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .favorite = !favorite;
                queue(ui.ctx(), &self.project, &self.key, &self.preferences, None);
                ui.ctx().data_mut(|data| {
                    let id = egui::Id::new("tvbox_episode_changes");
                    let mut changes = data.remove_temp::<Vec<Change>>(id).unwrap_or_default();
                    if let Some(change) = changes
                        .iter_mut()
                        .find(|change| change.project == self.project && change.key == self.key)
                    {
                        change.favorite = Some((
                            SavedMovie {
                                site: self.site.key.clone(),
                                site_name: self.site.name.clone(),
                                movie: card_movie(&self.movie),
                            },
                            !favorite,
                        ));
                    }
                    data.insert_temp(id, changes);
                });
            }
        });
        let mut settings = read_preferences(&self.preferences);
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(tr("显示方式"));
            changed |= ui
                .selectable_value(&mut settings.numbers, true, tr("编号"))
                .changed();
            changed |= ui
                .selectable_value(&mut settings.numbers, false, tr("名称"))
                .changed();
        });
        if changed {
            self.preferences
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .numbers = settings.numbers;
            queue(ui.ctx(), &self.project, &self.key, &self.preferences, None);
        }
        let bounds = ui.available_rect_before_wrap();
        let footer_id = ui
            .id()
            .with(("tvbox_player_footer_height", bounds.width().round() as i32));
        let height = ui
            .ctx()
            .data(|data| data.get_temp::<f32>(footer_id))
            .unwrap_or(100.0)
            .min(bounds.height());
        let footer = egui::Rect::from_min_max(
            egui::pos2(bounds.left(), bounds.bottom() - height),
            bounds.max,
        );
        let footer_result = ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            ui.separator();
            if preview.audio_only_codec().is_some(){
                let mut mode=read_preferences(&self.preferences).audio_mode.min(2);
                let old=mode;
                ui.horizontal(|ui|{ui.label(tr("播放模式"));egui::ComboBox::from_id_salt("tvbox_audio_mode").selected_text(tr(["顺序播放","随机播放","单曲循环"][mode as usize])).show_ui(ui,|ui|{for (i,name) in ["顺序播放","随机播放","单曲循环"].iter().enumerate(){ui.selectable_value(&mut mode,i as u8,tr(name));}});});
                if old!=mode{self.preferences.lock().unwrap_or_else(|e|e.into_inner()).audio_mode=mode;self.audio_shuffle.clear();queue(ui.ctx(),&self.project,&self.key,&self.preferences,None);}
            }else{
            settings_ui_impl(
                ui,
                &self.project,
                &self.key,
                &self.preferences,
                preview
                    .playlist_duration()
                    .map(|_| preview.playlist_position()),
                preview
                    .playlist_duration()
                    .filter(|d| d.is_finite() && *d > 0.0),
                false,
            );
            }
        });
        let measured = (footer_result.response.rect.height() + 4.0).max(28.0);
        if (measured - height).abs() > 1.0 {
            ui.ctx()
                .data_mut(|data| data.insert_temp(footer_id, measured));
            ui.ctx().request_repaint();
        }
        let middle = egui::Rect::from_min_max(
            bounds.min,
            egui::pos2(bounds.right(), (footer.top() - 4.0).max(bounds.top())),
        );
        let chosen = ui
            .scope_builder(egui::UiBuilder::new().max_rect(middle), |ui| {
                picker(
                    ui,
                    &self.movie,
                    &self.preferences,
                    &mut self.panel_line,
                    &mut self.panel_range,
                    false,
                    false,
                    false,
                )
            })
            .inner;
        if let Some((line, episode)) = chosen {
            self.request_selected(ui.ctx(), line, episode, Some(preview));
        }
        ui.allocate_rect(bounds, egui::Sense::hover());
    }
    fn try_auto_line(&mut self,ctx:&egui::Context,preview:&crate::media_preview::Preview)->bool{
        if !self.auto_switch.load(Ordering::Relaxed)||lines(&self.movie).len()<2{return false;}
        if self.fallback_exhausted{return true;}
        let (line,episode)=self.resolution_failed.unwrap_or((self.line,self.episode));
        if self.resolution_failed.is_none()&&self.fallback_refreshed.insert(line){
            self.resume_after_reload=self.recovery_resume(preview);
            self.auto_switch_pending=true;self.auto_switch_failure=None;
            self.request(ctx,line,episode);
            return true;
        }
        self.fallback_tried.insert(line);
        if self.fallback_tried.len()>=16{self.fallback_exhausted=true;return true;}
        let Some((target,index))=next_auto_line(&self.movie,line,episode,&self.fallback_tried)else{
            self.fallback_exhausted=true;return true;
        };
        self.fallback_tried.insert(target);
        self.resume_after_reload=self.recovery_resume(preview);
        self.auto_switch_failure=self.resolution_failed.map(|(line,episode)|(line,episode,self.error.clone()));
        self.auto_switch_pending=true;
        self.request(ctx,target,index);
        true
    }
    fn prepare_playback(&mut self,ctx:&egui::Context,preview:&mut crate::media_preview::Preview)->(usize,usize,bool) {
        if self.pending.is_none() && self.resolution_failed.is_none() && preview.has_media_info() && !preview.playlist_failed() && !preview.playback_starting() {
            if preview.playlist_playing() && self.refreshed_position.is_some_and(|position|preview.playlist_position()>position+5.0) {
                self.refreshed_position=None;self.automatic_refresh=Default::default();self.fallback_tried.clear();self.fallback_refreshed.clear();self.fallback_exhausted=false;
            }
            if !preview.playlist_playing() {self.paused_since.get_or_insert_with(std::time::Instant::now);}
            else if self.paused_since.take().is_some_and(|at|at.elapsed()>=std::time::Duration::from_secs(60)) {

                self.resume_after_reload=Some((preview.playlist_position(),true));
                self.request(ctx,self.line,self.episode);
            }
        }
        if (preview.playlist_failed()||self.resolution_failed.is_some()) && self.pending.is_none() {
            let now=std::time::Instant::now();
            if self.try_auto_line(ctx,preview) {
                // The route budget owns recovery until success or exhaustion.
            } else if self.automatic_refresh.allow_at(preview.playlist_position(),now) {
                let (line,episode)=self.resolution_failed.unwrap_or((self.line,self.episode));
                self.resume_after_reload = self.recovery_resume(preview);
                self.request(ctx,line,episode);
            } else if self.automatic_refresh.attempts<3 {
                if let Some(next)=self.automatic_refresh.next {ctx.request_repaint_after(next.saturating_duration_since(now));}
            }
        } else if !preview.playlist_failed() && self.pending.is_none() && preview.has_media_info() && !preview.playback_starting() {
            self.last_playing = preview.playlist_playing();
        }
        let (control_line,control_episode)=self.control_selection();
        preview.enable_episode_controls(control_episode > 0);
        let was_failed=preview.playlist_failed();
        preview.set_episode_resolution(self.pending.is_some(),self.resolution_failed.is_some(),self.different_episode,self.resolution_target());
        (control_line,control_episode,was_failed)
    }

    fn finish_playback_tick(&mut self,ctx:&egui::Context,preview:&mut crate::media_preview::Preview,path:&Path,was_failed:bool) {
        if !self.history_recorded && preview.playlist_playing() {
            self.history_recorded = true;
            {
                let mut preferences = self.preferences.lock().unwrap_or_else(|e| e.into_inner());
                if !preferences.watched || preferences.watched_line != self.line || preferences.watched_episode != self.episode {
                    preferences.watched_position=0.0;
                }
                preferences.watched = true;
                preferences.watched_line = self.line;
                preferences.watched_episode = self.episode;
                if let Some((source,entries))=lines(&self.movie).get(self.line){
                    preferences.watched_source=source.clone();preferences.watched_id=entries.get(self.episode).map(|(_,id)|id.clone()).unwrap_or_default();
                }
                preferences.grouped_episodes=true;
                preferences.watched_name = lines(&self.movie)
                    .get(self.line)
                    .and_then(|(_, episodes)| episodes.get(self.episode))
                    .map(|(name, _)| name.clone())
                    .unwrap_or_default();
            }
            queue(
                ctx,
                &self.project,
                &self.key,
                &self.preferences,
                Some(SavedMovie {
                    site: self.site.key.clone(),
                    site_name: self.site.name.clone(),
                    movie: self.movie.clone(),
                }),
            );
        }
        if self.history_recorded && self.pending.is_none() && self.resolution_failed.is_none() && preview.has_media_info() && !preview.playlist_failed() {
            let position=finite_seconds(preview.playlist_position());
            let changed={let mut prefs=self.preferences.lock().unwrap_or_else(|e|e.into_inner());
                let threshold=if preview.playlist_playing(){5.0}else{0.1};
                if prefs.watched_line==self.line && prefs.watched_episode==self.episode && (prefs.watched_position-position).abs()>=threshold {prefs.watched_position=position;true}else{false}};
            if changed {queue(ctx,&self.project,&self.key,&self.preferences,None);}
        }
        let retry = preview.take_episode_retry();
        let next = preview.take_playlist_next();
        let previous = preview.take_playlist_previous();
        let ended = preview.take_playlist_end();
        if next || previous {
            let step=if next{EpisodeStep::Next}else{EpisodeStep::Previous};
            self.navigate(ctx,step,preview.audio_only_codec().is_some());
        } else if let Some(retry)=retry {
            self.retry_episode(ctx,preview,retry);
        }
        if self.pending.is_some() {
            preview.pause();
            return;
        }
        // A decoder failure may first appear inside preview.show, after this
        // frame's recovery decision. Schedule that decision once.
        if !was_failed && preview.playlist_failed(){ctx.request_repaint();}
        if next || previous || self.finished || preview.playlist_failed() || self.resolution_failed.is_some() {
            return;
        }
        let mut effective_settings=read_preferences(&self.preferences);
        if preview.audio_only_codec().is_some(){effective_settings.enabled=false;}
        let action = advance(
            &effective_settings,
            preview.playlist_duration(),
            preview.playlist_position(),
            preview.playlist_playing(),
            ended,
        );
        if action != Advance::Invalid && self.error == tr("片头片尾设置无效，请检查秒数与媒体时长")
        {
            self.error.clear();
        }
        match action {
            Advance::Intro(position) => preview.playlist_seek(ctx, path, position),
            Advance::Next => {
                preview.pause();
                self.finished = true;
                self.navigate(ctx,EpisodeStep::Ended,preview.audio_only_codec().is_some());
            }
            Advance::Invalid => {
                preview.pause();
                self.error = tr("片头片尾设置无效，请检查秒数与媒体时长").into();
            }
            Advance::Wait => {}
        }
    }

    #[cfg(windows)]
    pub(crate) fn lyric_action(&mut self,ctx:&egui::Context,action:crate::tray::Action,preview:Option<&mut crate::media_preview::Preview>,path:&std::path::Path){
        use crate::tray::Action;
        match action {
            Action::Previous=>self.navigate(ctx,EpisodeStep::Previous,true),
            Action::Next=>self.navigate(ctx,EpisodeStep::Next,true),
            Action::Toggle=>{
                let failed=self.resolution_failed.is_some() || self.pending.is_some() || !self.error.is_empty()
                    || preview.as_ref().is_none_or(|p|p.playlist_failed());
                if failed {
                    if let Some(p)=preview {self.retry_episode(ctx,p,EpisodeRetry::Resume);}
                    else {let (line,episode)=self.control_selection();self.request(ctx,line,episode);}
                } else if let Some(p)=preview {p.toggle_playback(ctx,path);}
            }
            _=>{}
        }
        ctx.request_repaint();
    }
    pub(crate) fn lyric_tracks(&self)->crate::media_preview::audio_mini::State {
        let (line,current)=self.control_selection();
        let mut tracks=crate::media_preview::audio_mini::State::default();
        tracks.items=lines(&self.movie).into_iter().nth(line).map_or_else(Vec::new,|(_,items)|{
            items.into_iter().enumerate().map(|(i,(name,_))|(i,name)).collect()
        });
        tracks.current=current;
        tracks.mode=read_preferences(&self.preferences).audio_mode.min(2);
        tracks
    }
    pub(crate) fn apply_lyric_tracks(&mut self,ctx:&egui::Context,tracks:crate::media_preview::audio_mini::State){
        if tracks.mode_changed {
            self.preferences.lock().unwrap_or_else(|e|e.into_inner()).audio_mode=tracks.mode;
            self.audio_shuffle.clear();
            queue(ctx,&self.project,&self.key,&self.preferences,None);
        }
        if let Some(index)=tracks.pick {self.request_selected(ctx,self.control_selection().0,index,None);}
    }

    pub(crate) fn background_audio(&mut self,ctx:&egui::Context,preview:&mut crate::media_preview::Preview,path:&Path) {
        let (_,_,was_failed)=self.prepare_playback(ctx,preview);
        preview.set_unresolved_error((!self.error.is_empty()).then(||self.error.clone()));
        preview.background_audio(ctx,path);
        self.finish_playback_tick(ctx,preview,path,was_failed);
    }

    pub(crate) fn render(
        &mut self,
        ui: &mut egui::Ui,
        preview: &mut crate::media_preview::Preview,
        path: &Path,
        fullscreen: bool,
    ) {
        let (control_line,control_episode,was_failed)=self.prepare_playback(ui.ctx(),preview);
        let compact = crate::media_preview::floating::is_window(ui.ctx())
            && !crate::media_preview::is_fullscreen(ui.ctx());
        let open = if compact {
            self.compact_open
        } else {
            self.panel_open
        };
        if compact && open {
            crate::media_preview::keep_controls_visible(ui.ctx());
        }
        preview.set_unresolved_error((!self.error.is_empty()).then(||self.error.clone()));
        if compact && preview.is_audio_presentation(){
            preview.audio_mini.items=lines(&self.movie).get(control_line).map_or_else(Vec::new,|(_,items)|items.iter().enumerate().map(|(i,(name,_))|(i,name.clone())).collect());
            preview.audio_mini.current=control_episode;preview.audio_mini.mode=read_preferences(&self.preferences).audio_mode.min(2);
            preview.show(ui,path);
            if preview.audio_mini.mode_changed{preview.audio_mini.mode_changed=false;self.preferences.lock().unwrap_or_else(|e|e.into_inner()).audio_mode=preview.audio_mini.mode;self.audio_shuffle.clear();queue(ui.ctx(),&self.project,&self.key,&self.preferences,None);}
            if let Some(index)=preview.audio_mini.pick.take(){self.request_selected(ui.ctx(),control_line,index,None);}
        }else{
        let bounds = ui.available_rect_before_wrap();
        let controls_visible =
            !fullscreen || crate::media_preview::fullscreen_controls_visible(ui.ctx());
        let minimum=212.0+if fullscreen{16.0}else{0.0};
        let max_width = if compact {
            (bounds.width()*0.65).max(minimum).min(480.0).min((bounds.width()-40.0).max(1.0))
        } else if bounds.width()<640.0 {
            (bounds.width()-40.0).max(1.0)
        } else {
            (bounds.width()/3.0-6.0).max(minimum).min((bounds.width()-40.0).max(1.0))
        };
        let min_width = minimum.min(max_width);
        self.panel_width = self.panel_width.clamp(min_width, max_width);
        let animated = ui
            .ctx()
            .animate_bool(egui::Id::new(("tvbox_episode_open", path, compact)), open);
        let panel_width = if animated <= 0.001 {
            0.0
        } else {
            (self.panel_width + 6.0) * animated
        };
        let max_height = (bounds.height() - if compact{96.0}else{136.0}).max(1.0);
        let min_height = (if compact{200.0}else{settings_height(self.panel_width) + 200.0}).min(max_height);
        let floating_height =
            (bounds.height() * self.panel_height_ratio).clamp(min_height, max_height);

        let floating = (fullscreen && panel_width > 6.0).then(|| {
            egui::Rect::from_center_size(
                egui::pos2(bounds.right() - 1.0/ui.ctx().pixels_per_point() - panel_width / 2.0, bounds.center().y),
                egui::vec2(panel_width, floating_height),
            )
        });
        let (now, pointer, moved) = ui.input(|input| {
            (
                input.time,
                input.pointer.hover_pos(),
                input
                    .events
                    .iter()
                    .any(|event| matches!(event, egui::Event::PointerMoved(_))),
            )
        });
        if moved && pointer.is_some_and(|pos| bounds.contains(pos)) {
            self.arrow_last_motion = Some(now);
        }
        let interactive =
            controls_visible && self.arrow_last_motion.is_some_and(|last| now - last < 1.0);
        if let Some(rect) = floating.filter(|_| controls_visible) {
            ui.ctx().data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("media_overlay_exclusion"),
                    rect.expand2(egui::vec2(24.0, 0.0)),
                )
            });
        }
        preview.set_overlay_interactive(interactive);
        preview.set_sidebar_width(if fullscreen { 0.0 } else { panel_width });
        preview.show(ui, path);
        ui.ctx()
            .data_mut(|data| data.remove::<egui::Rect>(egui::Id::new("media_overlay_exclusion")));
        let player = preview.canvas_rect().unwrap_or(bounds);
        let panel = if fullscreen {
            floating
        } else {
            preview.sidebar_rect().or_else(|| {
                (panel_width > 6.0).then(|| {
                    egui::Rect::from_min_max(
                        egui::pos2(bounds.right() - panel_width, bounds.top()),
                        egui::pos2(bounds.right(), bounds.bottom() - 36.0),
                    )
                })
            })
        };
        if controls_visible && animated > 0.01 {
            if let Some(rect) = panel {
                let full_width=self.panel_width+6.0;
                let mut render = |ui: &mut egui::Ui| {
                    ui.set_clip_rect(rect.intersect(ui.ctx().content_rect()));
                    let divider = egui::Rect::from_min_max(
                        rect.left_top(),
                        rect.left_bottom()+egui::vec2(6.0,0.0),
                    );
                    let response = ui.interact(
                        divider,
                        ui.id().with("tvbox_panel_resize"),
                        egui::Sense::drag(),
                    );
                    if response.hovered() || response.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    if response.dragged() {
                        self.panel_width = (self.panel_width
                            - ui.input(|input| input.pointer.delta().x))
                        .clamp(min_width, max_width);
                    }
                    if fullscreen {
                        for (edge, sign) in [(0, -1.0), (1, 1.0)] {
                            let y = if edge == 0 {
                                rect.top()
                            } else {
                                rect.bottom() - 6.0
                            };
                            let handle = egui::Rect::from_min_size(
                                egui::pos2(rect.left() + 6.0, y),
                                egui::vec2((rect.width() - 12.0).max(1.0), 6.0),
                            );
                            let response = ui.interact(
                                handle,
                                ui.id().with(("tvbox_panel_height", edge)),
                                egui::Sense::drag(),
                            );
                            if response.hovered() || response.dragged() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                            }
                            if response.dragged() {
                                self.panel_height_ratio = (floating_height
                                    + sign * 2.0 * ui.input(|input| input.pointer.delta().y))
                                .clamp(min_height, max_height)
                                    / bounds.height().max(1.0);
                            }
                        }
                    }
                    self.panel(ui, preview);
                };
                if fullscreen {
                    egui::Area::new(egui::Id::new(("tvbox_fullscreen_episodes", path)))
                        .order(egui::Order::Foreground)
                        .constrain(false)
                        .movable(false)
                        .fixed_pos(rect.min)
                        .show(ui.ctx(), |ui| {
                            // Slide a fixed-size layout under a shrinking clip, never reflow on animation.
                            ui.set_width(full_width);
                            ui.set_height(floating_height);
                            ui.set_clip_rect(rect.intersect(ui.ctx().content_rect()));
                            egui::Frame::NONE
                                .fill(ui.visuals().window_fill().gamma_multiply(0.45_f32))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    ui.visuals()
                                        .widgets
                                        .noninteractive
                                        .fg_stroke
                                        .color
                                        .gamma_multiply(0.5_f32),
                                ))
                                .inner_margin(egui::Margin {
                                    left: 14,
                                    right: 6,
                                    top: 14,
                                    bottom: 14,
                                })
                                .corner_radius(egui::CornerRadius {
                                    nw: 30,
                                    ne: 0,
                                    sw: 30,
                                    se: 0,
                                })
                                .show(ui, |ui| {
                                    let size = (egui::vec2(full_width, floating_height) - egui::vec2(22.0, 30.0))
                                        .max(egui::vec2(1.0, 1.0));
                                    ui.set_min_size(size);
                                    ui.set_max_size(size);
                                    render(ui);
                                });
                        });
                } else {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), render);
                }
            }
        }
        let arrow = if let Some(rect) = floating {
            egui::Rect::from_center_size(
                egui::pos2(rect.left() - 12.0, rect.center().y),
                egui::vec2(24.0, 60.0),
            )
        } else {
            preview.overlay_rect().unwrap_or_else(|| {
                egui::Rect::from_center_size(
                    egui::pos2(player.right() - 12.0, player.center().y),
                    egui::vec2(24.0, 60.0),
                )
            })
        };
        if interactive && pointer.is_some_and(|pos| player.contains(pos) || arrow.contains(pos)) {
            if let Some(last)=self.arrow_last_motion {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((last+1.0-now).clamp(0.0,1.0)));
            }
            egui::Area::new(egui::Id::new(("tvbox_episode_toggle", path)))
                .order(egui::Order::Foreground)
                .fixed_pos(arrow.min)
                .show(ui.ctx(), |ui| {
                    let response = ui.add_sized(
                        arrow.size(),
                        egui::Button::new("").fill(egui::Color32::from_black_alpha(110)),
                    );
                    let icon = egui::Rect::from_center_size(
                        response.rect.center(),
                        egui::vec2(18.0, 18.0),
                    );
                    crate::icons::paint(
                        ui,
                        if open {
                            crate::icons::Icon::ChevronRight
                        } else {
                            crate::icons::Icon::ChevronLeft
                        },
                        icon,
                        egui::Color32::WHITE,
                    );
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(tr(if open {
                            "收起播放列表"
                        } else {
                            "展开播放列表"
                        }))
                        .clicked()
                    {
                        if compact {
                            self.compact_open = !self.compact_open;
                        } else {
                            self.panel_open = !self.panel_open;
                        }
                    }
                });
        }
        }
        self.finish_playback_tick(ui.ctx(),preview,path,was_failed);
    }
}

impl Player {
    fn navigate(&mut self,ctx:&egui::Context,step:EpisodeStep,audio:bool) {
        let (line,current)=self.control_selection();
        let episode=if step==EpisodeStep::Previous {
            let Some(previous)=current.checked_sub(1) else{return;};
            previous
        }else if audio{self.next_audio_episode(step==EpisodeStep::Ended)}else{current+1};
        self.request_selected(ctx,line,episode,None);
    }
    fn next_audio_episode(&mut self,ended:bool)->usize {
        let (line,episode)=self.control_selection();
        let mode=read_preferences(&self.preferences).audio_mode;
        if mode==2&&ended{return episode;}
        let count=lines(&self.movie).get(line).map_or(0,|(_,items)|items.len());
        if count==0{return episode;}
        if mode==1 {
            self.audio_shuffle.retain(|&index|index<count&&index!=episode);
            if self.audio_shuffle.is_empty(){self.audio_shuffle=crate::playlist::shuffle_order(count,episode,true,&mut self.audio_random);}
            self.audio_shuffle.pop().unwrap_or(episode)
        }else{(episode+1)%count}
    }
}

impl Drop for Player {fn drop(&mut self){self.resolve_cancel.store(true,Ordering::Relaxed);}}

#[cfg(test)]
mod tests {
    fn reconnect_player() -> Player {
        let site = Site {
            key: "first:fixture".into(), subscription: "first".into(),
            source_url: "fixture.cjs".into(), api: "http://127.0.0.1:1/spider/fixture".into(),
            enabled: true, ..Default::default()
        };
        let movie = Movie {
            vod_play_from: "main".into(), vod_play_url: "one$a#two$b".into(), ..Default::default()
        };
        Player::new(Path::new("reconnect-player.utv"), site, movie,
            Arc::new(Mutex::new(Preferences::default())), 0, 0)
    }

    #[test]
    fn song_list_requires_multiple_entries_on_the_active_line() {
        let mut player = reconnect_player();
        player.movie.vod_play_from = "main$$$single".into();
        player.movie.vod_play_url = "one$a#two$b$$$only$c".into();
        assert!(player.has_song_list());
        player.line = 1;
        assert!(!player.has_song_list());
    }

    #[test]
    fn reconnect_only_rebinds_the_same_subscription_and_keeps_healthy_playback_idle() {
        let ctx = egui::Context::default();
        let mut player = reconnect_player();
        let next = Site { api: "http://127.0.0.1:2/spider/fixture".into(), ..player.site.clone() };
        let mut sites = vec![
            Site { key: "first:other".into(), ..next.clone() },
            Site { subscription: "second".into(), ..next.clone() },
            Site { source_url: "other.cjs".into(), ..next.clone() },
            Site { kind: SiteKind::Cms, ..next.clone() },
        ];
        let initialized = HashSet::from([next.key.clone()]);
        player.fallback_exhausted = true;
        player.follow_sites(&ctx, &sites, &initialized);
        assert_ne!(player.site.api, next.api);
        assert!(player.fallback_exhausted);
        sites.push(next.clone());
        player.follow_sites(&ctx, &sites, &initialized);
        assert_eq!(player.site.api, next.api);
        assert!(!player.fallback_exhausted);
        assert!(!player.initialize_on_play);
        assert!(player.pending.is_none());
        player.automatic_refresh.attempts = 2;
        sites.reverse();
        player.follow_sites(&ctx, &sites, &initialized);
        assert_eq!(player.automatic_refresh.attempts, 2);
    }

    #[test]
    fn reconnect_initializes_new_service_and_replays_pending_or_failed_episode_once() {
        use std::io::{BufRead, BufReader, Read};
        use std::time::{Duration, Instant};
        let ctx = egui::Context::default();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = format!("http://{}/spider/fixture", listener.local_addr().unwrap());
        let worker = std::thread::spawn(move || {
            for route in ["init", "play", "play"] {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader = BufReader::new(&stream);
                let mut first = String::new();
                reader.read_line(&mut first).unwrap();
                assert!(first.starts_with(&format!("POST /spider/fixture/{route} ")));
                let mut length = 0;
                for line in reader.by_ref().lines() {
                    let line = line.unwrap();
                    if line.is_empty() { break; }
                    if let Some((name, value)) = line.split_once(':') {
                        if name.eq_ignore_ascii_case("content-length") { length = value.trim().parse().unwrap(); }
                    }
                }
                let mut bytes = vec![0; length];
                reader.read_exact(&mut bytes).unwrap();
                let request: Value = serde_json::from_slice(&bytes).unwrap();
                let response = if route == "init" {
                    assert_eq!(request["ext"]["id"], "updated");
                    "{}"
                } else {
                    assert_eq!(request["id"], "b");
                    r#"{"url":"http://127.0.0.1/new.m3u8","parse":0}"#
                };
                write!(stream, "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{response}", response.len()).unwrap();
            }
        });
        for pending in [true, false] {
            let mut player = reconnect_player();
            let site = Site { api: api.clone(), ext: json!({"id":"updated"}), ..player.site.clone() };
            let resume = Some((68.25, false));
            let mut initialized = HashSet::new();
            if pending {
                let (tx, rx) = mpsc::channel();
                player.pending = Some((rx, 0, 1));
                player.resume_after_reload = resume;
                tx.send(Err("old service".into())).unwrap();
            } else {
                initialized.insert(site.key.clone());
                player.resolution_failed = Some((0, 1));
                player.failed_resume = resume;
                player.fallback_exhausted = true;
            }
            let old = player.resolve_cancel.clone();
            let sites = [site];
            player.follow_sites(&ctx, &sites, &initialized);
            assert!(old.load(Ordering::Relaxed));
            let current = player.resolve_cancel.clone();
            let deadline = Instant::now() + Duration::from_secs(5);
            let (source, actual) = loop {
                player.follow_sites(&ctx, &sites, &initialized);
                assert!(Arc::ptr_eq(&current, &player.resolve_cancel));
                if let Some(result) = player.poll(&ctx) { break result; }
                assert!(player.pending.is_some() && Instant::now() < deadline, "{}", player.error);
                std::thread::sleep(Duration::from_millis(5));
            };
            assert_eq!(source.url, "http://127.0.0.1/new.m3u8");
            assert_eq!(actual, resume);
            assert_eq!(player.episode, 1);
            assert!(!player.initialize_on_play && !player.fallback_exhausted);
        }
        worker.join().unwrap();
    }

    #[test]
    fn auto_line_setting_is_live_shared_and_project_scoped(){
        let ctx=egui::Context::default();let path=Path::new("live-auto-lines.utv");
        let first=auto_switch_setting(&ctx,path,true);let second=auto_switch_setting(&ctx,path,false);
        assert!(Arc::ptr_eq(&first,&second));assert!(!first.load(Ordering::Relaxed));
        assert!(auto_switch_setting(&ctx,Path::new("other.utv"),true).load(Ordering::Relaxed));
    }
    #[test]
    fn auto_line_skips_missing_ambiguous_and_previously_tried_episodes(){
        let movie=Movie{vod_play_from:"a$$$b$$$c".into(),vod_play_url:"第1集$a1#第2集$a2#第3集$a3$$$第1集$b1#第2集$b2$$$第3集$c3#第1集$c1#第2集$c2".into(),..Default::default()};
        let mut tried=HashSet::from([0]);assert_eq!(next_auto_line(&movie,0,2,&tried),Some((2,0)));
        tried.insert(2);assert_eq!(next_auto_line(&movie,0,2,&tried),None);
        let entries=|names:&[&str]|names.iter().map(|name|(name.to_string(),name.to_string())).collect::<Vec<_>>();
        assert_eq!(matching_auto_episode(&entries(&["other","unrelated"]),&entries(&["chapter A","chapter B"]),1),None);
        assert_eq!(matching_auto_episode(&entries(&["第2集","第2集"]),&entries(&["第1集","第2集"]),1),None);
        assert_eq!(matching_auto_episode(&entries(&["HD"]),&entries(&["正片"]),0),Some(0));
    }
    #[test]
    fn disabling_auto_line_cancels_pending_result_before_it_can_replace_manual_playback(){
        let ctx=egui::Context::default();let prefs=Arc::new(Mutex::new(Preferences::default()));
        let mut player=Player::new(Path::new("auto-line-cancel.utv"),Site::default(),Movie::default(),prefs,0,0);
        let (_tx,rx)=mpsc::channel();player.pending=Some((rx,1,0));player.auto_switch_pending=true;
        player.auto_switch_failure=Some((0,0,"original failure".into()));
        player.auto_switch.store(false,Ordering::Relaxed);
        assert!(player.poll(&ctx).is_none());assert!(player.pending.is_none());
        assert!(player.resolve_cancel.load(Ordering::Relaxed));assert_eq!(player.line,0);
        assert_eq!(player.error,"original failure");assert_eq!(player.resolution_failed,Some((0,0)));
    }
    #[test]
    fn exhausted_auto_line_budget_stops_and_disabled_mode_keeps_old_recovery_path(){
        let ctx=egui::Context::default();let mut player=Player::new(Path::new("auto-line-budget.utv"),Site::default(),
            Movie{vod_play_from:"a$$$b".into(),vod_play_url:"第1集$a$$$第1集$b".into(),..Default::default()},Arc::new(Mutex::new(Preferences::default())),0,0);
        player.fallback_tried=HashSet::from([0,1]);player.fallback_refreshed=HashSet::from([0,1]);let preview=crate::media_preview::Preview::default();
        assert!(player.try_auto_line(&ctx,&preview));assert!(player.fallback_exhausted);assert!(player.pending.is_none());
        player.auto_switch.store(false,Ordering::Relaxed);assert!(!player.try_auto_line(&ctx,&preview));
    }
    #[test]
    fn playback_failure_refreshes_current_url_once_before_selecting_an_alternate_line(){
        let ctx=egui::Context::default();let mut player=Player::new(Path::new("refresh-before-switch.utv"),Site::default(),
            Movie{vod_play_from:"a$$$b".into(),vod_play_url:"第1集$a$$$第1集$b".into(),..Default::default()},Arc::new(Mutex::new(Preferences::default())),0,0);
        let preview=crate::media_preview::Preview::default();
        assert!(player.try_auto_line(&ctx,&preview));
        assert_eq!(player.pending.as_ref().map(|(_,line,episode)|(*line,*episode)),Some((0,0)));
        assert!(player.fallback_refreshed.contains(&0));assert!(player.fallback_tried.is_empty());
        player.cancel_pending_selection();player.resolution_failed=Some((0,0));
        assert!(player.try_auto_line(&ctx,&preview));
        assert_eq!(player.pending.as_ref().map(|(_,line,episode)|(*line,*episode)),Some((1,0)));
        player.cancel_pending_selection();
    }
    #[test]
    fn episode_sidebar_does_not_repeat_playback_error_text(){
        use super::*;
        let ctx=egui::Context::default();
        let mut player=Player::new(Path::new("sidebar-error-test.utv"),Site::default(),Movie::default(),Arc::new(Mutex::new(Preferences::default())),0,0);
        player.error="private-playback-error-marker".into();
        let preview=crate::media_preview::Preview::default();
        let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(260.0,600.0))),..Default::default()},|ctx|{
            crate::egui_compat::CentralPanel::default().show(ctx,|ui|player.panel(ui,&preview));
        });
        assert!(!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::epaint::Shape::Text(text) if text.galley.text().contains("private-playback-error-marker"))));
    }
    #[test]
    fn line_browsing_matches_episode_numbers_and_does_not_force_a_missing_episode(){
        let entries=|numbers:&[usize]|numbers.iter().map(|number|(format!("第{number}集"),number.to_string())).collect::<Vec<_>>();
        let old=entries(&[1,2,3]);assert_eq!(matching_episode(&entries(&[3,2,1]),&old,1),Some(1));
        assert_eq!(matching_episode(&entries(&[2,3]),&old,2),Some(1));
        assert_eq!(matching_episode(&entries(&[1,2]),&old,2),None);
        assert_eq!(matching_episode(&entries(&[4,5,6]),&old,2),None);
    }
    #[test]
    fn compact_selector_arrows_scroll_without_changing_selection_or_row_height(){
        let ctx=egui::Context::default();
        let items=(0..24).map(|i|(format!("Route-{i:02}"),None)).collect::<Vec<_>>();
        let mut selected=0;
        let mut frame=|events:Vec<egui::Event>|{
            let mut result=None;
            let _output=crate::egui_compat::run_headless(&ctx,egui::RawInput{
                screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(300.,200.))),events,..Default::default()
            },|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{
                let mut child=ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(260.,100.))).layout(egui::Layout::top_down(egui::Align::Min)));
                let id=child.id().with("test_strip");
                compact_selector(&mut child,"test_strip",&items,&mut selected);
                result=Some((ctx.data(|data|data.get_temp::<(f32,f32,f32)>(id)).unwrap(),child.min_rect().height(),selected));
            });});result.unwrap()
        };
        frame(vec![]);let initial=frame(vec![]);
        assert!(initial.0.1>500. && initial.1<=26.,"overflow must stay in one row: {initial:?}");
        let button=|pos,pressed|egui::Event::PointerButton{pos,pressed,button:egui::PointerButton::Primary,modifiers:egui::Modifiers::NONE};
        let right=egui::pos2(250.,12.);
        frame(vec![egui::Event::PointerMoved(right),button(right,true)]);
        frame(vec![button(right,false)]);let scrolled=frame(vec![]);
        assert!(scrolled.0.0>10.,"right arrow must scroll: {scrolled:?}");assert_eq!(scrolled.2,0);
        let left=egui::pos2(10.,12.);
        frame(vec![egui::Event::PointerMoved(left),button(left,true)]);
        frame(vec![button(left,false)]);let returned=frame(vec![]);
        assert!(returned.0.0<scrolled.0.0,"left arrow must scroll back");assert_eq!(returned.2,0);assert!(returned.1<=26.);
    }
    #[test]
    fn normal_sidebar_limits_routes_and_ranges_to_three_rows(){
        let ctx=egui::Context::default();
        let entries=(1..=1000).map(|i|format!("Episode {i}${i}")).collect::<Vec<_>>().join("#");
        let movie=Movie{vod_play_from:(0..24).map(|i|format!("Route-{i:02}")).collect::<Vec<_>>().join("$$$"),vod_play_url:vec![entries;24].join("$$$"),..Default::default()};
        let preferences=Arc::new(Mutex::new(Preferences::default()));let mut line=0;let mut range=0;
        let output=crate::egui_compat::run_headless(&ctx,egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(236.,400.))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{picker(ui,&movie,&preferences,&mut line,&mut range,false,false,false);});});
        let visible_rows=|routes:bool|output.shapes.iter().filter_map(|shape|if let egui::Shape::Text(text)=&shape.shape{
            let label=text.galley.text();let matches=if routes{label.starts_with("Route-")}else{label.contains('–')};
            (matches&&shape.clip_rect.contains(text.pos)&&shape.clip_rect.contains(text.pos+text.galley.size())).then_some(text.pos.y.round() as i32)
        }else{None}).collect::<std::collections::BTreeSet<_>>();
        let route_rows=visible_rows(true);let range_rows=visible_rows(false);
        assert!((2..=3).contains(&route_rows.len()),"route rows: {route_rows:?}");assert!((2..=3).contains(&range_rows.len()),"range rows: {range_rows:?}");
        let episode_y=output.shapes.iter().find_map(|shape|if let egui::Shape::Text(text)=&shape.shape{(text.galley.text()=="1").then_some(text.pos.y)}else{None}).unwrap();
        assert!(episode_y-(*route_rows.first().unwrap() as f32)<150.,"routes and ranges must leave room for episode buttons: {episode_y}");
    }
    #[test]
    fn many_compact_routes_and_ranges_remain_two_rows(){
        let ctx=egui::Context::default();
        let entries=(1..=520).map(|i|format!("Episode {i}${i}")).collect::<Vec<_>>().join("#");
        let movie=Movie{vod_play_from:(0..20).map(|i|format!("Route-{i:02}")).collect::<Vec<_>>().join("$$$"),vod_play_url:vec![entries;20].join("$$$"),..Default::default()};
        let preferences=Arc::new(Mutex::new(Preferences::default()));let mut line=0;let mut range=0;
        let output=crate::egui_compat::run_headless(&ctx,egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(300.,320.))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{picker(ui,&movie,&preferences,&mut line,&mut range,false,false,true);});});
        let positions=|prefix:&str|output.shapes.iter().filter_map(|shape|if let egui::Shape::Text(text)=&shape.shape{(text.galley.text().starts_with(prefix)).then_some(text.pos.y)}else{None}).collect::<Vec<_>>();
        let routes=positions("Route-");assert!(!routes.is_empty());assert!(routes.iter().all(|y|(*y-routes[0]).abs()<0.1));
        let find=|word:&str|output.shapes.iter().find_map(|shape|if let egui::Shape::Text(text)=&shape.shape{(text.galley.text()==word).then_some(text.pos.y)}else{None}).unwrap();
        assert!(find("1–40")-routes[0]<32.);assert!(find("1")-find("1–40")<50.);
    }
    #[test]
    fn episode_pagination_stays_intrinsic_height_in_normal_and_compact_panels(){
        let ctx=egui::Context::default();
        let movie=Movie{vod_play_from:"Line".into(),vod_play_url:(1..=51).map(|i|format!("Episode {i}${i}")).collect::<Vec<_>>().join("#"),..Default::default()};
        let preferences=Arc::new(Mutex::new(Preferences{numbers:true,..Default::default()}));
        for compact in [false,true]{
            let mut line=0;let mut range=1;
            let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(260.0,320.0))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{picker(ui,&movie,&preferences,&mut line,&mut range,false,false,compact);});});
            let find=|word:&str|output.shapes.iter().find_map(|shape|if let egui::epaint::Shape::Text(text)=&shape.shape{(text.galley.text()==word).then_some(text.pos.y)}else{None}).unwrap();
            let route=find("Line");let page=find("41–51");let episode=find("41");
            assert!(page-route<50.0,"pagination consumed remaining height: compact={compact} {route} {page}");
            assert!(episode-page<65.0,"episode grid displaced below pager: compact={compact} {page} {episode}");
        }
    }
    #[test]
    fn manual_selection_cancels_pending_recovery_and_drops_stale_result_receiver(){
        let mut player=Player::new(Path::new("cancel-selection.utv"),Site::default(),Movie::default(),Arc::new(Mutex::new(Preferences::default())),0,0);
        let (tx,rx)=mpsc::channel();player.pending=Some((rx,0,0));let old_cancel=player.resolve_cancel.clone();
        player.cancel_pending_selection();assert!(old_cancel.load(Ordering::Relaxed));assert!(player.pending.is_none());
        assert!(tx.send(Err("obsolete response".into())).is_err());
    }
    fn resolved_episode()->crate::network_video::Source {
        crate::network_video::Source{lyrics:None,url:"https://example.org/fresh.m3u8".into(),title:"Episode".into(),video:Vec::new(),audio:Vec::new(),selected_video:0,selected_audio:0}
    }
    #[test]
    fn retry_reuses_pending_lookup_and_last_seek_wins_over_paused_and_saved_progress(){
        let ctx=egui::Context::default();
        let mut player=reconnect_player();
        let preview=crate::media_preview::Preview::for_playlist(23.0,false);
        let (tx,rx)=mpsc::channel();
        player.pending=Some((rx,0,0));
        player.auto_switch_pending=true;
        player.resume_after_reload=Some((45.25,false));
        player.failed_resume=Some((12.5,false));
        player.initial_resume=Some(88.0);
        player.fallback_exhausted=true;
        player.retry_episode(&ctx,&preview,EpisodeRetry::Resume);
        assert_eq!(player.resume_after_reload,Some((45.25,true)));
        assert!(!player.auto_switch_pending&&!player.fallback_exhausted);
        player.auto_switch.store(false,Ordering::Relaxed);
        player.retry_episode(&ctx,&preview,EpisodeRetry::Fraction(0.4));
        player.retry_episode(&ctx,&preview,EpisodeRetry::Seek(75.125));
        tx.send(Ok(resolved_episode())).unwrap();
        player.retry_episode(&ctx,&preview,EpisodeRetry::Seek(0.0));
        assert_eq!(player.resolution_target(),Some(EpisodeRetry::Seek(0.0)));
        assert_eq!(player.poll(&ctx).unwrap().1,Some((0.0,true)));
        assert_eq!(player.take_initial_resume(),None);
        assert_eq!(player.take_initial_fraction(),None);
    }
    #[test]
    fn new_episode_fraction_survives_failed_lookup_without_reusing_old_duration_or_progress(){
        let ctx=egui::Context::default();
        let mut player=reconnect_player();
        let previous=crate::media_preview::Preview::for_playlist(712.0,false);
        player.different_episode=true;
        player.history_recorded=true;
        let (tx,rx)=mpsc::channel();
        player.pending=Some((rx,0,1));
        player.retry_episode(&ctx,&previous,EpisodeRetry::Resume);
        assert_eq!(player.resume_after_reload,None);
        player.retry_episode(&ctx,&previous,EpisodeRetry::Fraction(0.625));
        assert_eq!(player.take_initial_fraction(),None);
        tx.send(Err("resolution failed".into())).unwrap();
        assert!(player.poll(&ctx).is_none());
        assert_eq!(player.control_selection(),(0,1));
        assert_eq!(player.take_initial_fraction(),None);
        assert_eq!(player.resolution_target(),Some(EpisodeRetry::Fraction(0.625)));
        let (tx,rx)=mpsc::channel();
        player.pending=Some((rx,0,1));
        player.resolution_failed=None;
        player.retry_episode(&ctx,&previous,EpisodeRetry::Resume);
        tx.send(Ok(resolved_episode())).unwrap();
        assert_eq!(player.poll(&ctx).unwrap().1,None);
        assert_eq!(player.episode,1);
        assert!(!player.different_episode&&!player.history_recorded);
        assert_eq!(player.take_initial_resume(),None);
        assert_eq!(player.take_initial_fraction(),Some(0.625));
        assert_eq!(player.take_initial_fraction(),None);
    }
    #[test]
    fn transport_navigation_cancels_old_lookup_and_uses_the_pending_episode_as_origin(){
        let ctx=egui::Context::default();
        let mut player=reconnect_player();
        player.site=Site::default();
        let (tx,rx)=mpsc::channel();
        player.pending=Some((rx,0,0));
        player.auto_switch_pending=true;
        player.initial_resume=Some(701.0);
        player.initial_fraction=Some(0.25);
        player.resume_after_reload=Some((50.5,true));
        let old=player.resolve_cancel.clone();
        player.navigate(&ctx,EpisodeStep::Next,false);
        assert!(old.load(Ordering::Relaxed));
        assert!(tx.send(Ok(resolved_episode())).is_err());
        assert_eq!(player.control_selection(),(0,1));
        assert!(player.different_episode);
        assert_eq!(player.resolution_target(),None);
        let second=player.resolve_cancel.clone();
        player.navigate(&ctx,EpisodeStep::Next,false);
        assert!(!second.load(Ordering::Relaxed));
        assert_eq!(player.next_audio_episode(false),0);
        player.navigate(&ctx,EpisodeStep::Previous,false);
        assert!(second.load(Ordering::Relaxed));
        assert_eq!(player.control_selection(),(0,0));
        player.cancel_pending_selection();
    }
    #[test]
    fn automatic_refresh_is_bounded_and_backed_off_but_new_seek_gets_a_fresh_budget(){
        let mut budget=RefreshBudget::default();let now=std::time::Instant::now();
        assert!(budget.allow_at(608.441,now));assert!(!budget.allow_at(608.441,now));
        assert!(budget.allow_at(608.441,now+std::time::Duration::from_secs(2)));
        assert!(budget.allow_at(608.441,now+std::time::Duration::from_secs(4)));
        assert!(!budget.allow_at(608.441,now+std::time::Duration::from_secs(20)));
        assert!(budget.allow_at(800.0,now+std::time::Duration::from_secs(20)));
    }
    #[test]
    fn library_resume_prefers_watched_episode_and_preserves_only_matching_progress(){
        let movie=Movie{vod_play_from:"A$$$B".into(),vod_play_url:"one$a#two$b$$$three$c".into(),..Default::default()};
        let prefs=Arc::new(Mutex::new(Preferences{watched:true,watched_line:0,watched_episode:1,watched_position:128.5,line:1,episode:0,..Default::default()}));
        assert_eq!(resume_selection(&movie,&prefs),Some((0,1)));
        let mut player=Player::new(Path::new("missing-resume-test.utv"),Site::default(),movie.clone(),prefs.clone(),0,1);
        player.restore_saved_position();assert_eq!(player.take_initial_resume(),Some(128.5));assert_eq!(player.take_initial_resume(),None);
        player.episode=0;player.restore_saved_position();assert_eq!(player.take_initial_resume(),None);
        prefs.lock().unwrap().watched_episode=999;assert_eq!(resume_selection(&movie,&prefs),Some((0,1)));
        assert_eq!(resume_selection(&Movie::default(),&prefs),None);
        let legacy:Preferences=serde_json::from_value(json!({"watched":true})).unwrap();assert_eq!(legacy.watched_position,0.0);
    }
    use super::*;
    #[test]
    fn refreshed_episode_source_returns_resume_state_without_marking_new_episode() {
        let ctx=egui::Context::default();
        let prefs=Arc::new(Mutex::new(Preferences::default()));
        let mut player=Player::new(Path::new("missing-recovery-test.utv"),Site::default(),Movie::default(),prefs,0,0);
        player.history_recorded=true;
        player.panel_line=1;player.panel_range=2;
        player.automatic_refresh.attempts=1;
        player.resume_after_reload=Some((728.704,false));
        let (tx,rx)=mpsc::channel();
        player.pending=Some((rx,0,0));
        tx.send(Ok(resolved_episode())).unwrap();
        let (source,resume)=player.poll(&ctx).unwrap();
        assert!(source.url.contains("fresh"));
        assert_eq!(resume,Some((728.704,false)));
        assert!(player.history_recorded);
        assert_eq!(player.automatic_refresh.attempts,1);
        assert!(player.pending.is_none());
        assert_eq!(player.episode,0);
        assert_eq!((player.panel_line,player.panel_range),(1,2));
    }

    #[test]
    fn numeric_labels_use_episode_numbers_inside_source_filenames() {
        assert_eq!(episode_number("[1010.0MB]200x.mp4【T /200-237】", 0), 200);
        assert_eq!(episode_number("[1.7GB]240 4K.mkv【Folder】", 0), 240);
        assert_eq!(episode_number("第02集", 9), 2);
        assert_eq!(episode_number("S01E12", 0), 12);
        assert_eq!(episode_number("【3】第三个故事", 0), 3);
        assert_eq!(episode_number("预告片", 4), 5);
    }
    #[test]
    fn per_series_key_includes_site_and_id() {
        assert_ne!(key("a", "1"), key("a", "2"));
        assert_ne!(key("a", "1"), key("b", "1"));
        assert_ne!(key("a:b", "c"), key("a", "b:c"));
    }
    #[test]
    fn skip_and_advance_boundaries() {
        let p = Preferences {
            enabled: true,
            intro: 10.0,
            outro: 20.0,
            ..Default::default()
        };
        assert_eq!(
            advance(&p, Some(100.0), 0.0, true, false),
            Advance::Intro(10.0)
        );
        assert_eq!(advance(&p, Some(100.0), 79.0, true, false), Advance::Wait);
        assert_eq!(advance(&p, Some(100.0), 80.0, true, false), Advance::Next);
        assert_eq!(advance(&p, Some(100.0), 80.0, false, false), Advance::Wait);
        assert_eq!(advance(&p, Some(30.0), 0.0, true, false), Advance::Invalid);
        assert_eq!(advance(&p, None, 100.0, true, false), Advance::Wait);
        assert_eq!(advance(&p, None, 100.0, false, true), Advance::Next);
    }
    #[test]
    fn native_groups_preserve_original_ids_and_migrate_legacy_resume_without_touching_movie(){
        use base64::Engine;
        let id=|series:&str,episode:usize|base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(&json!({"vodPlayFrom":"duanju","playUrl":format!("zijian_{series}_{episode}")})).unwrap());
        let mut raw=Vec::new();
        for series in ["6987676091519339527","7273803481230609465","7436995448662936601"]{raw.push(format!("{}${}",raw.len()+1,id(series,1)));}
        for episode in 1..=97{raw.push(format!("{}${}",raw.len()+1,id("7424393093450828862",episode)));}
        let movie=Movie{vod_id:"330731".into(),vod_name:"龙在江湖".into(),vod_play_from:"VIP短剧$$$NS蓝光-1".into(),vod_play_url:format!("{}$$$合集上$collection-one#合集下$collection-two",raw.join("#")),..Default::default()};
        let original=movie.vod_play_url.clone();let projected=lines(&movie);
        assert_eq!(projected.iter().map(|(_,entries)|entries.len()).collect::<Vec<_>>(),[1,1,1,97,2]);
        assert_eq!(projected[3].1[0],("1".into(),id("7424393093450828862",1)));
        assert_eq!(projected[3].1[96],("97".into(),id("7424393093450828862",97)));
        assert_eq!(projected[4].0,"NS蓝光-1");assert_eq!(projected[4].1[0].0,"合集上");
        assert!(matching_auto_episode(&projected[0].1,&projected[3].1,0).is_none());
        assert!(matching_auto_episode(&projected[4].1,&projected[3].1,0).is_none());
        let prefs=Arc::new(Mutex::new(Preferences{line:1,episode:1,selected:true,watched:true,watched_line:0,watched_episode:99,watched_name:"100".into(),watched_position:83.5,favorite:true,..Default::default()}));
        assert_eq!(resume_selection(&movie,&prefs),Some((3,96)));
        let migrated=read_preferences(&prefs);assert_eq!((migrated.line,migrated.episode),(4,1));
        assert_eq!(migrated.watched_position,83.5);assert_eq!(migrated.watched_name,"97");assert!(migrated.favorite);
        assert_eq!(migrated.watched_id,id("7424393093450828862",97));
        assert_eq!(movie.vod_play_url,original);assert_eq!(movie.vod_id,"330731");
        let saved=serde_json::to_vec(&migrated).unwrap();let restored=Arc::new(Mutex::new(serde_json::from_slice::<Preferences>(&saved).unwrap()));
        let changed=Movie{vod_play_url:format!("{}#{}$$$合集上$collection-one#合集下$collection-two",raw[0],raw[3..].join("#")),..movie.clone()};
        assert_eq!(resume_selection(&changed,&restored),Some((1,96)));assert_eq!(read_preferences(&restored).watched_position,83.5);
        let missing=Movie{vod_play_url:raw[0].clone(),..movie.clone()};assert_eq!(resume_selection(&missing,&restored),None);
        assert_eq!(read_preferences(&restored).watched_position,83.5);
    }
    #[test]
    fn unrecognized_mixed_payloads_keep_original_lines_and_names(){
        let movie=Movie{vod_play_from:"A".into(),vod_play_url:"99$not-base64#100$also-unknown".into(),..Default::default()};
        assert_eq!(lines(&movie),raw_lines(&movie));
    }
    #[test]
    fn episode_parser_keeps_order_and_lines() {
        let movie = Movie {
            vod_play_from: "A$$$B".into(),
            vod_play_url: "第一集$id1#第二集$id2$$$正片$id3".into(),
            ..Default::default()
        };
        let parsed = lines(&movie);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].1[1], ("第二集".into(), "id2".into()));
        assert_eq!(parsed[1].0, "B");
    }
}
