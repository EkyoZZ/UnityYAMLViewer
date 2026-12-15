use super::*;
use std::{collections::VecDeque, sync::Mutex};
#[path="search_relevance.rs"]
mod relevance;

struct Page {
    entries: Vec<Movie>,
    page: u32,
    pages: u32,
}
struct Group {
    site: Site,
    rank: usize,
    data: Page,
}
struct Reply {
    generation: u64,
    site: Site,
    rank: usize,
    initial: bool,
    result: Result<Page, String>,
}
pub(super) struct Aggregate {
    pub active: bool,
    pub query: String,
    groups: Vec<Group>,
    filter: Option<String>,
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    generation: u64,
    cancel: Arc<AtomicBool>,
    requested: String,
    pub done: usize,
    pub total: usize,
    received: bool,
    paging: HashSet<String>,
    pub error: String,
    reported: bool,
    failed_more: HashSet<String>,
    preferred: String,
    ranked: Vec<(usize,usize)>,
    visible: Vec<(usize,usize)>,
    counts: Vec<usize>,
}
impl Default for Aggregate {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            active: false,
            query: String::new(),
            groups: Vec::new(),
            filter: None,
            tx,
            rx,
            generation: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            requested: String::new(),
            done: 0,
            total: 0,
            received: false,
            paging: HashSet::new(),
            error: String::new(),
            reported: false,
            failed_more: HashSet::new(),
            preferred:String::new(),ranked:Vec::new(),visible:Vec::new(),counts:Vec::new(),
        }
    }
}
impl Drop for Aggregate {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
fn prioritized(sites: &[Site], current: &str) -> Vec<Site> {
    let mut sites: Vec<_> = sites
        .iter()
        .filter(|site| site.searchable && (!site.retained || site.key == current))
        .cloned()
        .collect();
    sites.sort_by_key(|site| site.key != current);
    sites
}
fn fetch(site: &Site, query: &str, page: u32, initialize: bool) -> Result<Page, String> {
    if initialize {
        site.initialize(5)?;
    }
    let value = site.request(
        "search",
        &json!({"wd":query,"key":query,"page":page.to_string(),"pg":page.to_string(),"quick":false}),
        12,
    )?;
    if !value["list"].is_array() {
        return Err(tr("影视接口未返回影片列表").into());
    }
    let entries = movies(&value)?;
    let pages = value["pagecount"]
        .as_u64()
        .or_else(|| value["pagecount"].as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(if entries.is_empty() {
            page as u64
        } else {
            page as u64 + 1
        })
        .clamp(1, 100000) as u32;
    Ok(Page {
        entries,
        page,
        pages,
    })
}
impl Aggregate {
    pub fn close(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.generation = self.generation.wrapping_add(1);
        self.groups.clear();
        self.ranked.clear();
        self.visible.clear();
        self.counts.clear();
        self.filter = None;
        self.active = false;
        self.done = 0;
        self.total = 0;
        self.error.clear();
        self.reported = true;
        self.paging.clear();
        self.failed_more.clear();
    }
    pub fn start(
        &mut self,
        ctx: &egui::Context,
        query: String,
        sites: &[Site],
        current: &str,
        lease: Option<ServiceLease>,
    ) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        self.generation = self.generation.wrapping_add(1);
        let sites = prioritized(sites, current);
        self.total = sites.len();
        self.done = 0;
        self.received = false;
        self.requested = query.clone();
        self.preferred = current.to_owned();
        self.paging.clear();
        self.failed_more.clear();
        self.error.clear();
        self.reported = false;
        if sites.is_empty() {
            self.error = tr("没有支持搜索的站点").into();
            return;
        }
        let queue = Arc::new(Mutex::new(
            sites.into_iter().enumerate().collect::<VecDeque<_>>(),
        ));
        for _ in 0..4.min(self.total) {
            let queue = queue.clone();
            let cancel = self.cancel.clone();
            let query = query.clone();
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            let generation = self.generation;
            let lease = lease.clone();
            std::thread::spawn(move || {
                let _lease = lease;
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let Some((rank, site)) =
                        queue.lock().unwrap_or_else(|e| e.into_inner()).pop_front()
                    else {
                        break;
                    };
                    let result = fetch(&site, &query, 1, true);
                    if tx
                        .send(Reply {
                            generation,
                            site,
                            rank,
                            initial: true,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }
    }
    // Returns true only when a new query has its first valid response.
    pub fn poll(&mut self) -> bool {
        let mut activated = false;
        let mut changed = false;
        while let Ok(reply) = self.rx.try_recv() {
            if reply.generation != self.generation {
                continue;
            }
            if reply.initial {
                self.done += 1;
            } else {
                self.paging.remove(&reply.site.key);
            }
            match reply.result {
                Ok(data) => {
                    changed = true;
                    if reply.initial && !self.received {
                        self.groups.clear();
                        self.filter = None;
                        self.query = self.requested.clone();
                        self.active = true;
                        self.received = true;
                        activated = true;
                    }
                    if let Some(group) = self
                        .groups
                        .iter_mut()
                        .find(|group| group.site.key == reply.site.key)
                    {
                        if !reply.initial && data.page == group.data.page + 1 {
                            let mut known: HashSet<_> =
                                group.data.entries.iter().map(movie_key).collect();
                            let original = group.data.entries.len();
                            group.data.entries.extend(
                                data.entries
                                    .into_iter()
                                    .filter(|movie| known.insert(movie_key(movie))),
                            );
                            if group.data.entries.len() == original {
                                group.data.pages = group.data.page;
                            } else {
                                group.data.page = data.page;
                                group.data.pages = data.pages;
                            }
                        } else if reply.initial {
                            group.data = data;
                        }
                    } else {
                        self.groups.push(Group {
                            site: reply.site,
                            rank: reply.rank,
                            data,
                        });
                        self.groups.sort_by_key(|group| group.rank);
                    }
                }
                Err(error) => {
                    if !reply.initial {
                        self.failed_more.insert(reply.site.key.clone());
                        self.error = error;
                    }
                }
            }
        }
        if changed {self.rebuild_ranking();}
        if self.total > 0 && self.done == self.total && !self.received && !self.reported {
            self.error = tr("搜索失败，未能取得站点结果").into();
            self.reported = true;
        }
        activated
    }
    pub fn running(&self) -> bool {
        self.done < self.total || !self.paging.is_empty()
    }
    fn rebuild_ranking(&mut self) {
        let query=relevance::Query::new(&self.query);
        let mut scored=Vec::new();
        self.counts=vec![0;self.groups.len()];
        for (group_index,group) in self.groups.iter().enumerate(){
            for (entry_index,movie) in group.data.entries.iter().enumerate(){
                if let Some(score)=query.score(&movie.vod_name){scored.push((score,group_index,entry_index));self.counts[group_index]+=1;}
            }
        }
        scored.sort_by(|a,b|{
            let ga=&self.groups[a.1];let gb=&self.groups[b.1];
            let ma=&ga.data.entries[a.2];let mb=&gb.data.entries[b.2];
            b.0.cmp(&a.0)
                .then_with(||(ga.site.key!=self.preferred).cmp(&(gb.site.key!=self.preferred)))
                .then_with(||ga.rank.cmp(&gb.rank))
                .then_with(||ma.vod_name.cmp(&mb.vod_name))
                .then_with(||movie_key(ma).cmp(&movie_key(mb)))
        });
        self.ranked=scored.into_iter().map(|(_,group,entry)|(group,entry)).collect();
        self.rebuild_visible();
    }
    fn rebuild_visible(&mut self){
        self.visible=self.ranked.iter().copied().filter(|(group,_)|self.filter.as_ref().is_none_or(|key|key==&self.groups[*group].site.key)).collect();
    }
    #[cfg(test)]
    pub fn items(&self) -> Vec<(String, Movie)> {
        self.visible.iter().map(|&(group,entry)|(self.groups[group].site.key.clone(),self.groups[group].data.entries[entry].clone())).collect()
    }
    pub fn sidebar(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.strong(format!("{} ({}/{})", tr("搜索"), self.done, self.total));
            changed |= ui
                .selectable_value(&mut self.filter, None, tr("全部显示"))
                .changed();
        });
        egui::ScrollArea::vertical()
            .id_salt("tvbox_search_sites")
            .show(ui, |ui| {
                for (index,group) in self.groups.iter().enumerate() {
                    let count=self.counts.get(index).copied().unwrap_or(0);
                    if count>0 {
                        changed |= ui
                            .add_sized(
                                [155.0, 30.0],
                                egui::Button::new(format!(
                                    "{} ({})",
                                    group.site.name,
                                    count
                                ))
                                .selected(self.filter.as_ref() == Some(&group.site.key))
                                .truncate(),
                            )
                            .on_hover_text(&group.site.name)
                            .clicked()
                            .then(|| {
                                self.filter = Some(group.site.key.clone());
                                true
                            })
                            .unwrap_or(false);
                    }
                }
            });
        if changed {self.rebuild_visible();}
        changed
    }
    pub fn item_count(&self) -> usize {
        self.visible.len()
    }
    pub fn item_at(&self, index: usize) -> Option<(String, Movie)> {
        let &(group,entry)=self.visible.get(index)?;
        Some((self.groups[group].site.key.clone(),card_movie(&self.groups[group].data.entries[entry])))
    }
    pub fn has_more(&self)->bool {
        self.groups.iter().any(|group|self.filter.as_ref().is_none_or(|key|key==&group.site.key)&&group.data.page<group.data.pages&&!group.data.entries.is_empty())
    }
    pub fn has_retry(&self) -> bool {
        !self.failed_more.is_empty()
    }
    pub fn retry(&mut self) {
        self.failed_more.clear();
    }
    pub fn load_more(&mut self, ctx: &egui::Context, lease: Option<ServiceLease>) {
        let capacity = 2usize.saturating_sub(self.paging.len());
        if capacity == 0 {
            return;
        }
        let mut candidates: Vec<_> = self
            .groups
            .iter()
            .filter(|group| {
                self.filter
                    .as_ref()
                    .is_none_or(|key| *key == group.site.key)
                    && !self.paging.contains(&group.site.key)
                    && !self.failed_more.contains(&group.site.key)
                    && group.data.page < group.data.pages
                    && !group.data.entries.is_empty()
            })
            .collect();
        candidates.sort_by_key(|group| (group.data.page, group.rank));
        let requests: Vec<_> = candidates
            .into_iter()
            .take(capacity)
            .map(|group| (group.site.clone(), group.rank, group.data.page + 1))
            .collect();
        for (site, rank, page) in requests {
            let generation = self.generation;
            let query = self.query.clone();
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            let lease = lease.clone();
            self.paging.insert(site.key.clone());
            std::thread::spawn(move || {
                let _lease = lease;
                let result = fetch(&site, &query, page, false);
                let _ = tx.send(Reply {
                    generation,
                    site,
                    rank,
                    initial: false,
                    result,
                });
                ctx.request_repaint();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn global_relevance_beats_current_site_and_arrival_order_only_breaks_exact_ties_by_config(){
        let collect=|reverse:bool|{
            let mut result=Aggregate::default();result.generation=1;result.total=2;result.requested="庆余年".into();result.preferred="current".into();
            let mut sources=vec![(0,"current",vec![("c-exact","庆余年"),("c-typo","庆鱼年"),("c-noise","余生")]),(1,"other",vec![("o-exact","庆余年"),("o-contains","庆余年第二季")])];
            if reverse{sources.reverse();}
            for(rank,key,movies)in sources{
                result.tx.send(Reply{generation:1,rank,site:site(key),initial:true,result:Ok(Page{entries:movies.into_iter().map(|(id,name)|Movie{vod_id:id.into(),vod_name:name.into(),..Default::default()}).collect(),page:1,pages:1})}).unwrap();result.poll();
            }
            let ids=result.items().iter().map(|(_,movie)|movie.vod_id.clone()).collect::<Vec<_>>();
            assert_eq!(result.item_at(0).unwrap().1.vod_id,"c-exact");assert_eq!(result.counts,vec![2,2]);
            result.filter=Some("other".into());result.rebuild_visible();assert_eq!(result.item_count(),2);assert_eq!(result.item_at(1).unwrap().1.vod_id,"o-contains");
            ids
        };
        assert_eq!(collect(false),vec!["c-exact","o-exact","o-contains","c-typo"]);assert_eq!(collect(false),collect(true));
    }
    #[test]
    fn filtered_initial_page_keeps_a_path_to_relevant_later_pages(){
        let mut result=Aggregate::default();result.generation=1;result.total=1;result.requested="庆余年".into();
        for(page,id,title)in [(1,"unrelated","余生"),(2,"match","庆余年")]{
            result.tx.send(Reply{generation:1,rank:0,site:site("a"),initial:page==1,result:Ok(Page{entries:vec![Movie{vod_id:id.into(),vod_name:title.into(),..Default::default()}],page,pages:3})}).unwrap();result.poll();
            if page==1{assert_eq!(result.item_count(),0);assert!(result.has_more());}
        }
        assert_eq!(result.item_count(),1);assert_eq!(result.item_at(0).unwrap().1.vod_id,"match");assert_eq!(result.groups[0].data.entries.len(),2);
    }
    fn site(key: &str) -> Site {
        Site {
            key: key.into(),
            searchable: true,
            ..Default::default()
        }
    }
    #[test]
    fn current_source_is_first_and_disabled_sources_are_omitted() {
        let mut disabled = site("off");
        disabled.searchable = false;
        let result = prioritized(&[site("a"), site("b"), disabled], "b");
        assert_eq!(
            result.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
            vec!["b", "a"]
        );
    }
    #[test]
    fn other_results_activate_before_current_site_returns_and_survive_its_failure(){
        let mut result=Aggregate::default();result.generation=1;result.total=2;result.requested="Movie".into();
        result.tx.send(Reply{generation:1,rank:1,site:site("healthy"),initial:true,result:Ok(Page{entries:vec![Movie{vod_id:"available".into(),vod_name:"Movie".into(),..Default::default()}],page:1,pages:1})}).unwrap();
        assert!(result.poll());assert!(result.active);assert_eq!(result.items()[0].0,"healthy");assert_eq!(result.done,1);assert!(result.running());
        result.tx.send(Reply{generation:1,rank:0,site:site("current"),initial:true,result:Err("timeout".into())}).unwrap();
        assert!(!result.poll());assert_eq!(result.done,2);assert!(!result.running());assert_eq!(result.items().len(),1);assert_eq!(result.items()[0].1.vod_id,"available");
    }
    #[test]
    fn delayed_sources_keep_priority_and_old_generations_are_ignored() {
        let mut result = Aggregate::default();
        result.generation = 2;
        result.total = 2;
        result.requested = "Movie".into();
        let page = || Page {
            entries: vec![Movie {
                vod_id: "1".into(),
                vod_name: "Movie".into(),
                ..Default::default()
            }],
            page: 1,
            pages: 1,
        };
        for (generation, rank, key) in [(1, 0, "stale"), (2, 1, "b"), (2, 0, "a")] {
            result
                .tx
                .send(Reply {
                    generation,
                    rank,
                    site: site(key),
                    initial: true,
                    result: Ok(page()),
                })
                .unwrap();
        }
        assert!(result.poll());
        assert_eq!(result.done, 2);
        assert_eq!(
            result
                .items()
                .iter()
                .map(|(s, _)| s.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }
    #[test]
    fn streamed_pages_append_once_and_repeated_pages_stop_loading() {
        let mut result = Aggregate::default();
        result.generation = 1;
        result.total = 1;
        result.requested = "Movie".into();
        let entry = |id: &str| Movie {
            vod_id: id.into(),
            vod_name: "Movie".into(),
            ..Default::default()
        };
        for (page, ids) in [(1, vec!["1"]), (2, vec!["1", "2"]), (3, vec!["2"])] {
            result
                .tx
                .send(Reply {
                    generation: 1,
                    site: site("a"),
                    rank: 0,
                    initial: page == 1,
                    result: Ok(Page {
                        page,
                        pages: 4,
                        entries: ids.into_iter().map(entry).collect(),
                    }),
                })
                .unwrap();
            result.poll();
        }
        assert_eq!(result.item_count(), 2);
        assert_eq!(result.item_at(1).unwrap().1.vod_id, "2");
        assert!(result.item_at(2).is_none());
        assert_eq!(result.groups[0].data.page, 2);
        assert_eq!(result.groups[0].data.pages, 2);
    }
}
