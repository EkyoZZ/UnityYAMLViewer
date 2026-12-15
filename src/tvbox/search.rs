use super::*;

#[derive(Default)]
pub(super) struct Suggestions {
    site: String,
    declared: Vec<(String, Vec<String>)>,
    groups: Vec<(String, Vec<String>)>,
    recommended:Vec<String>,
    requested: bool,
    pending: Option<mpsc::Receiver<(Option<Value>,Vec<(String,Vec<String>)>,String)>>,
    error:String,
}
fn words(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|item| {
                    item.as_str()
                        .or_else(|| item["keyword"].as_str())
                        .or_else(|| item["name"].as_str())
                        .or_else(|| item["vod_name"].as_str())
                })
                .map(str::trim)
                .filter(|word| !word.is_empty())
                .take(16)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
pub(crate) fn history_popup(ui: &mut egui::Ui, input: &egui::Response, history: &[String]) -> (Option<String>, bool, Option<usize>) {
    let id = input.id.with("search_history_popup");
    if input.gained_focus() || input.changed() || input.clicked() {
        egui::Popup::open_id(ui.ctx(), id);
    }
    crate::egui_compat::popup_above_or_below_widget(
        ui, id, input, crate::egui_compat::AboveOrBelow::Below,
        egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            ui.set_width(input.rect.width().max(240.0));
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                egui::ScrollArea::vertical().max_height(200.0)
                    .show(ui, |ui| history_ui(ui, history)).inner
            }).inner
        }
    ).unwrap_or_default()
}
fn history_caption(word: &str) -> String {
    const LIMIT: usize = 16;
    match word.char_indices().nth(LIMIT) {
        Some((end, _)) => format!("{}…", &word[..end]),
        None => word.to_owned(),
    }
}

pub(crate) fn history_ui(ui:&mut egui::Ui,history:&[String])->(Option<String>,bool,Option<usize>){
    let mut chosen=None;let mut clear_history=false;let mut remove_history=None;
                ui.horizontal(|ui| {
                    ui.strong(tr("搜索历史"));
                    clear_history = ui.add_enabled(!history.is_empty(), egui::Button::new(tr("清空历史")).small()).clicked();
                });
                if history.is_empty() {
                    ui.weak(tr("暂无搜索记录"));
                } else {
                    let max_history_width = ui.available_width().max(1.0);
                    ui.horizontal_wrapped(|ui| {
                        for (index, word) in history.iter().enumerate() {
                            let font = egui::TextStyle::Button.resolve(ui.style());
                            let caption = history_caption(word);
                            let text_width = ui.painter().layout_no_wrap(caption.clone(), font, ui.visuals().text_color()).size().x;
                            let button_width = text_width.ceil() + ui.spacing().button_padding.x * 2.0 + 2.0;
                            let width = (button_width + 18.0).min(max_history_width);
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, ui.spacing().interact_size.y),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    let button = egui::Button::new(caption);
                                    let response = if button_width + 18.0 <= max_history_width {
                                        ui.add(button.wrap_mode(egui::TextWrapMode::Extend))
                                    } else {
                                        ui.add_sized([(width-18.0).max(1.0),ui.spacing().interact_size.y],button.wrap_mode(egui::TextWrapMode::Wrap))
                                    };
                                    if response.on_hover_text(word).clicked() {
                                        chosen = Some(word.clone());
                                    }
                                    let remove=ui.add_sized([16.0,16.0],egui::Button::new("").frame(false));
                                    crate::icons::paint(ui,crate::icons::Icon::Close,remove.rect.shrink(3.0),ui.visuals().text_color());
                                    if remove.on_hover_text(tr("删除这条搜索历史")).clicked() {
                                        remove_history = Some(index);
                                    }
                                },
                            );
                        }
                    });
                }
    (chosen,clear_history,remove_history)
}
fn has_hot_data(home:Option<&Value>,groups:&[(String,Vec<String>)])->bool{
    groups.iter().any(|(_,words)|!words.is_empty())||home.is_some_and(|value|["hot_search","hotSearch","search_hot","hot"].iter().any(|field|!words(&value[*field]).is_empty()))
}
fn load_hot_source(site:&Site)->(Option<Value>,Vec<(String,Vec<String>)>,String){
            let state=BrowseState{site:site.key.clone(),category:String::new(),page:1,query:String::new(),search:false,extend:Default::default()};
            let result=fetch_content(&site,&state,true,true);
            let (home,error)=match result{Ok(value)=>(Some(value),String::new()),Err(error)=>(None,error)};
            let categories:Vec<_>=home.as_ref().and_then(|value|value["class"].as_array()).into_iter().flatten().filter_map(|value|{
                let name=value["type_name"].as_str()?;
                if !(name.contains('热')||name.contains('榜')||name.contains("排行")){return None;}
                let id=value["type_id"].as_str().map(str::to_owned).unwrap_or_else(||value["type_id"].as_i64().map(|id|id.to_string()).unwrap_or_default());(!id.is_empty()).then(||(id,name.to_owned()))
            }).take(4).collect();
            let groups=std::thread::scope(|scope|{
                let tasks:Vec<_>=categories.into_iter().map(|(id,name)|{
                    let site=site.clone();scope.spawn(move||{
                        let state=BrowseState{site:site.key.clone(),category:id,page:1,query:String::new(),search:false,extend:Default::default()};
                        let value=fetch_content(&site,&state,false,false).ok()?;let mut seen=HashSet::new();
                        let names:Vec<_>=movies(&value).ok()?.into_iter().map(|movie|movie.vod_name).filter(|name|!name.trim().is_empty()&&seen.insert(name.clone())).take(10).collect();
                        (!names.is_empty()).then_some((name,names))
                    })
                }).collect();tasks.into_iter().filter_map(|task|task.join().ok().flatten()).collect()
            });
    (home,groups,error)
}
impl Suggestions {
    fn retry(&mut self) {
        if self.pending.is_none() {self.requested=false;self.error.clear();}
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn update(&mut self, site: &str, value: &Value) {
        if self.site != site {
            self.reset();
            self.site = site.into();
        }
        if let Ok(movies)=movies(value){
            let mut seen=HashSet::new();let names:Vec<_>=movies.into_iter().map(|movie|movie.vod_name).filter(|name|!name.trim().is_empty()&&seen.insert(name.clone())).take(16).collect();
            if !names.is_empty(){self.recommended=names;}
        }
        for field in ["hot_search", "hotSearch", "search_hot", "hot"] {
            if let Some(value) = value.get(field) {
                let list = words(value);
                if !list.is_empty() {
                    self.declared = vec![(tr("热门搜索").into(), list)];
                    break;
                }
            }
        }
    }
    pub fn ensure(&mut self,ctx:&egui::Context,site:Site,fallback:Option<Site>){
        if self.site!=site.key {self.reset();self.site=site.key.clone();}
        if self.requested{return;}self.requested=true;
        let (tx,rx)=mpsc::channel();self.pending=Some(rx);let ctx=ctx.clone();
        std::thread::spawn(move||{
            let (mut home,mut groups,mut error)=load_hot_source(&site);
            if !has_hot_data(home.as_ref(),&groups){if let Some(fallback)=fallback.filter(|fallback|fallback.key!=site.key){
                let (fallback_home,fallback_groups,fallback_error)=load_hot_source(&fallback);
                if has_hot_data(fallback_home.as_ref(),&fallback_groups){
                    if let Some(feed)=fallback_home{
                        if let Some(value)=home.as_mut(){for field in ["hot_search","hotSearch","search_hot","hot"]{value[field]=feed[field].clone();}}
                        else{home=Some(feed);}
                    }
                    groups=fallback_groups;error.clear();
                }else if !fallback_error.is_empty()&&error.is_empty(){error=fallback_error;}
            }}
            let _=tx.send((home,groups,error));ctx.request_repaint();
        });
    }
    pub fn show(&mut self, ui: &mut egui::Ui, history: &[String]) -> (Option<String>, bool, Option<usize>) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((home,groups,error)) => {
                    if let Some(value)=home{let site=self.site.clone();self.update(&site,&value);}
                    self.error=error;
                    self.groups = groups;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {self.pending = None;self.error=tr("影视后台任务意外结束").into();},
                Err(_) => {}
            }
        }
        if !self.error.is_empty(){ui.horizontal_wrapped(|ui|{
            ui.colored_label(ui.visuals().error_fg_color,tr("推荐来源加载失败")).on_hover_text(&self.error);
            if ui.add_enabled(self.pending.is_none(),egui::Button::new(tr("重试加载"))).clicked(){self.retry();ui.ctx().request_repaint();}
        });}
        let mut chosen = None;
        let mut clear_history = false;
        let mut remove_history = None;
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.spacing_mut().button_padding.y = 1.0;
        egui::ScrollArea::vertical()
            .id_salt("tvbox_search_suggestions")
            .max_height(ui.available_height().max(1.0))
            .auto_shrink([false,false])
            .show(ui, |ui| {
                let (word,clear,remove)=history_ui(ui,history);chosen=word;clear_history=clear;remove_history=remove;
                ui.add_space(8.0);ui.strong(tr("推荐搜索"));
                if self.recommended.is_empty(){ui.weak(tr("暂无推荐搜索"));}
                else{ui.horizontal_wrapped(|ui|{for word in &self.recommended{if ui.button(word).clicked(){chosen=Some(word.clone());}}});}
                if self.declared.is_empty()&&self.groups.is_empty(){ui.add_space(8.0);ui.strong(tr("热门搜索"));ui.weak(tr("当前站点未提供热门搜索"));}
                for (name, words) in self.declared.iter().chain(self.groups.iter()) {
                    ui.add_space(4.0);
                    ui.strong(name);
                    ui.horizontal_wrapped(|ui| {
                        for word in words {
                            if ui.button(word).clicked() {
                                chosen = Some(word.clone());
                            }
                        }
                    });
                }
            });
        if self.pending.is_some(){ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));}
        (chosen, clear_history, remove_history)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn history_caption_only_shortens_after_sixteen_characters() {
        for word in ["剑来", "君九龄", "第九特区", "一二三四五六七八九十甲乙丙丁戊己"] {
            assert_eq!(super::history_caption(word), word);
        }
        assert_eq!(super::history_caption("一二三四五六七八九十甲乙丙丁戊己庚"), "一二三四五六七八九十甲乙丙丁戊己…");
    }
    use super::*;
    #[test]
    fn failed_recommendations_can_retry_without_discarding_known_source_data(){
        let mut suggestions=Suggestions::default();
        suggestions.update("one",&json!({"list":[{"vod_id":"1","vod_name":"Cached title"}]}));
        suggestions.requested=true;suggestions.error="temporary failure".into();
        suggestions.retry();
        assert!(!suggestions.requested);assert!(suggestions.error.is_empty());
        assert_eq!(suggestions.site,"one");assert_eq!(suggestions.recommended,vec!["Cached title"]);
        suggestions.update("one",&json!({"hot_search":["Recovered title"]}));
        assert_eq!(suggestions.declared[0].1,vec!["Recovered title"]);
    }
    #[test]
    fn recommendation_retry_does_not_duplicate_a_pending_request(){
        let(_tx,rx)=mpsc::channel();let mut suggestions=Suggestions{requested:true,pending:Some(rx),..Default::default()};
        suggestions.retry();assert!(suggestions.requested);assert!(suggestions.pending.is_some());
    }
    #[test]
    fn hot_fallback_requires_actual_hot_words_or_nonempty_rankings(){
        assert!(!has_hot_data(Some(&json!({"list":[{"vod_name":"Recommendation only"}]})),&[]));
        assert!(!has_hot_data(Some(&json!({"hot_search":[]})),&[("empty".into(),vec![])]));
        assert!(has_hot_data(Some(&json!({"hot_search":["Real trend"]})),&[]));
        assert!(has_hot_data(None,&[("Ranking".into(),vec!["Real title".into()])]));
    }
    #[test]
    fn recommendations_and_declared_hot_words_are_real_source_data(){
        let mut suggestions=Suggestions::default();
        suggestions.update("one",&json!({"list":[{"vod_id":"1","vod_name":"Real title"},{"vod_id":"2","vod_name":"Real title"}],"hot_search":["Hot title"]}));
        assert_eq!(suggestions.recommended,vec!["Real title"]);assert_eq!(suggestions.declared[0].1,vec!["Hot title"]);
        suggestions.update("two",&json!({"list":[]}));assert!(suggestions.recommended.is_empty());assert!(suggestions.declared.is_empty());
    }
    #[test]
    fn explicit_hot_words_ignore_empty_entries() {
        assert_eq!(
            words(&json!(["Movie A",{"keyword":"Movie B"},{"name":""},null])),
            vec!["Movie A", "Movie B"]
        );
    }
}
