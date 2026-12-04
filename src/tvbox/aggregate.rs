use super::*;
use std::{collections::VecDeque, sync::Mutex};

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
        runtime::initialize_timeout(&site.api, &site.ext, 5)?;
    }
    let value = runtime::request_timeout(
        &site.api,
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
        self.paging.clear();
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
        if self.total > 0 && self.done == self.total && !self.received && !self.reported {
            self.error = tr("搜索失败，未能取得站点结果").into();
            self.reported = true;
        }
        activated
    }
    pub fn running(&self) -> bool {
        self.done < self.total || !self.paging.is_empty()
    }
    #[cfg(test)]
    pub fn items(&self) -> Vec<(String, Movie)> {
        self.groups
            .iter()
            .filter(|group| {
                self.filter
                    .as_ref()
                    .is_none_or(|key| *key == group.site.key)
            })
            .flat_map(|group| {
                group
                    .data
                    .entries
                    .iter()
                    .cloned()
                    .map(|movie| (group.site.key.clone(), movie))
            })
            .collect()
    }
    pub fn sidebar(&mut self, ui: &mut egui::Ui) -> (bool, bool) {
        let mut changed = false;
        let mut back = false;
        ui.strong(format!("{} ({}/{})", tr("搜索"), self.done, self.total));
        ui.horizontal(|ui| {
            changed |= ui
                .selectable_value(&mut self.filter, None, tr("全部显示"))
                .changed();
            back = ui.button(tr("返回影视")).clicked();
        });
        egui::ScrollArea::vertical()
            .id_salt("tvbox_search_sites")
            .show(ui, |ui| {
                for group in &self.groups {
                    if !group.data.entries.is_empty() {
                        changed |= ui
                            .add_sized(
                                [155.0, 30.0],
                                egui::Button::new(format!(
                                    "{} ({})",
                                    group.site.name,
                                    group.data.entries.len()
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
        (changed, back)
    }
    pub fn item_count(&self) -> usize {
        self.groups
            .iter()
            .filter(|group| {
                self.filter
                    .as_ref()
                    .is_none_or(|key| *key == group.site.key)
            })
            .map(|group| group.data.entries.len())
            .sum()
    }
    pub fn item_at(&self, mut index: usize) -> Option<(String, Movie)> {
        for group in &self.groups {
            if self
                .filter
                .as_ref()
                .is_some_and(|key| *key != group.site.key)
            {
                continue;
            }
            if index < group.data.entries.len() {
                return Some((
                    group.site.key.clone(),
                    card_movie(&group.data.entries[index]),
                ));
            }
            index -= group.data.entries.len();
        }
        None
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
    fn delayed_sources_keep_priority_and_old_generations_are_ignored() {
        let mut result = Aggregate::default();
        result.generation = 2;
        result.total = 2;
        result.requested = "Movie".into();
        let page = || Page {
            entries: vec![Movie {
                vod_id: "1".into(),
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
