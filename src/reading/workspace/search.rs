use super::*;

struct Batch {
    url: String,
    name: String,
    items: Result<Vec<Book>, String>,
}

struct Run {
    rx: mpsc::Receiver<Batch>,
    stop: Arc<AtomicBool>,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub(super) struct Results {
    run: Option<Run>,
    books: Vec<Book>,
    priority: String,
    exact: bool,
    key: String,
    batches: Vec<(String, std::ops::Range<usize>)>,
    visible_before_page: usize,
    all: Vec<usize>,
    seen: HashSet<(String, String)>,
    names: HashMap<String, String>,
    order: Vec<String>,
    indices: HashMap<String, Vec<usize>>,
    filter: Option<usize>,
    next: HashSet<String>,
    done: usize,
    total: usize,
    errors: Vec<String>,
    reset_sidebar: bool,
}

fn normalized(value: &str) -> String {
    let value = value.trim();
    value
        .strip_prefix('《')
        .and_then(|s| s.strip_suffix('》'))
        .unwrap_or(value)
        .trim()
        .to_lowercase()
}
impl Results {
    pub(super) fn set_exact(&mut self, exact: bool) {
        if self.exact == exact {
            return;
        }
        let selected = self.filter.map(|i| self.order[i].clone());
        self.exact = exact;
        self.filter = None;
        self.order.clear();
        self.indices.clear();
        self.all.clear();
        self.reset_sidebar = true;
        let batches = std::mem::take(&mut self.batches);
        for (url, range) in &batches {
            self.index_batch(url, range.clone());
        }
        self.batches = batches;
        self.filter = selected.and_then(|url| self.order.iter().position(|id| id == &url));
        self.visible_before_page = 0;
    }
    fn index_batch(&mut self, url: &str, range: std::ops::Range<usize>) {
        let hits: Vec<_> = range
            .filter(|&i| {
                let book = &self.books[i];
                !self.exact
                    || normalized(&book.title) == self.key
                    || normalized(&book.author) == self.key
            })
            .collect();
        if hits.is_empty() {
            return;
        }
        let rows = self.indices.entry(url.to_owned()).or_default();
        let first = rows.is_empty();
        rows.extend_from_slice(&hits);
        if first && url == self.priority {
            self.order.insert(0, url.to_owned());
            self.filter = self.filter.map(|i| i + 1);
            self.all.splice(0..0, hits);
        } else {
            if first {
                self.order.push(url.to_owned());
            }
            self.all.extend(hits);
        }
    }
    pub(super) fn empty_message(&self, ui: &mut egui::Ui) {
        if self.exact && self.total > 0 && self.all.is_empty() {
            ui.label(tr("没有精准匹配的书名或作者"));
        }
        if self.total > 0 {
            ui.label(format!("{} ({}/{})", tr("搜索"), self.done, self.total));
            if !self.errors.is_empty() {
                ui.add(egui::Label::new(&self.errors[0]).truncate())
                    .on_hover_text(self.errors.join("\n"));
            }
        }
    }
    pub(super) fn running(&self) -> bool {
        self.run.is_some()
    }
    pub(super) fn len(&self) -> usize {
        self.filter
            .map_or(self.all.len(), |i| self.indices[&self.order[i]].len())
    }
    pub(super) fn book(&self, index: usize) -> &Book {
        &self.books[self
            .filter
            .map_or(self.all[index], |i| self.indices[&self.order[i]][index])]
    }
    pub(super) fn name(&self, url: &str) -> Option<&str> {
        self.names.get(url).map(String::as_str)
    }
    pub(super) fn start(
        &mut self,
        sources: &[Value],
        current: &str,
        aggregate: bool,
        key: String,
        page: usize,
        ctx: &egui::Context,
    ) {
        if page == 1 {
            *self = Self {
                reset_sidebar: true,
                priority: current.to_owned(),
                key: normalized(&key),
                exact: self.exact,
                ..Default::default()
            };
        }
        self.visible_before_page = self.all.len();
        let selected = self.select(sources, current, aggregate, page);
        self.next.clear();
        self.errors.clear();
        self.done = 0;
        self.total = selected.len();
        let (tx, rx) = mpsc::sync_channel(16);
        let stop = Arc::new(AtomicBool::new(false));
        self.run = Some(Run {
            rx,
            stop: stop.clone(),
        });
        let queue = Arc::new(std::sync::Mutex::new(selected.into_iter()));
        for _ in 0..self.total.min(4) {
            let (queue, tx, stop, key, ctx) = (
                queue.clone(),
                tx.clone(),
                stop.clone(),
                key.clone(),
                ctx.clone(),
            );
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    let Some(source) = queue.lock().unwrap().next() else {
                        break;
                    };
                    let url = engine::field(&source, "bookSourceUrl").to_owned();
                    let name = engine::field(&source, "bookSourceName").trim().to_owned();
                    let items = engine::listing(
                        &source,
                        engine::field(&source, "searchUrl"),
                        true,
                        &key,
                        page,
                    );
                    if tx.send(Batch { url, name, items }).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }
        ctx.request_repaint();
    }
    fn select(&self, sources: &[Value], current: &str, aggregate: bool, page: usize) -> Vec<Value> {
        let mut unique = HashSet::new();
        let mut selected: Vec<_> = sources
            .iter()
            .filter(|s| {
                let url = engine::field(s, "bookSourceUrl");
                s["enabled"].as_bool() != Some(false)
                    && s["bookSourceType"].as_u64().unwrap_or(0) == 0
                    && !engine::field(s, "searchUrl").trim().is_empty()
                    && (aggregate || current == url)
                    && (page == 1 || self.next.contains(url))
                    && unique.insert(url.to_owned())
            })
            .cloned()
            .collect();
        if let Some(i) = selected
            .iter()
            .position(|s| engine::field(s, "bookSourceUrl") == current)
        {
            selected[..=i].rotate_right(1);
        }
        selected
    }
    fn append(&mut self, batch: Batch) {
        self.done += 1;
        let Batch { url, name, items } = batch;
        let name = if name.is_empty() { url.clone() } else { name };
        match items {
            Ok(items) => {
                let before = self.books.len();
                for book in items {
                    if self.seen.insert((url.clone(), book.url.clone())) {
                        self.books.push(book);
                    }
                }
                if self.books.len() > before {
                    let range = before..self.books.len();
                    self.names.insert(url.clone(), name);
                    self.index_batch(&url, range.clone());
                    self.batches.push((url.clone(), range));
                    self.next.insert(url);
                }
            }
            Err(message) if self.errors.len() < 6 => self.errors.push(format!("{name}: {message}")),
            Err(_) => {}
        }
    }
    pub(super) fn poll(&mut self, ctx: &egui::Context) -> Option<bool> {
        for _ in 0..8 {
            match self.run.as_ref()?.rx.try_recv() {
                Ok(batch) => self.append(batch),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(100));
                    return None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.run = None;
                    if self.done != self.total {
                        self.errors.push(tr("阅读任务中断，请重试").into());
                    }
                    return Some(
                        !self.next.is_empty() && self.all.len() > self.visible_before_page,
                    );
                }
            }
        }
        ctx.request_repaint();
        None
    }
    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) -> bool {
        let old = self.filter;
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} ({}/{})", tr("搜索"), self.done, self.total));
            if ui
                .selectable_label(self.filter.is_none(), tr("全部显示"))
                .clicked()
            {
                self.filter = None;
            }
        });
        if self.running() {
            ui.horizontal(|ui| {
                ui.spinner();
                if ui.button(tr("取消")).clicked() {
                    self.run = None;
                    self.next.clear();
                }
            });
        }
        if !self.errors.is_empty() {
            ui.add(egui::Label::new(&self.errors[0]).truncate())
                .on_hover_text(self.errors.join("\n"));
        }
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("reading_search_sites")
            .auto_shrink([false, false]);
        if std::mem::take(&mut self.reset_sidebar) {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        scroll.show_rows(ui, 30., self.order.len(), |ui, range| {
            for i in range {
                let url = &self.order[i];
                let label = format!("{} ({})", self.names[url], self.indices[url].len());
                if ui
                    .add_sized(
                        [ui.available_width(), 30.],
                        egui::Button::new(&label)
                            .truncate()
                            .selected(self.filter == Some(i)),
                    )
                    .on_hover_text(label)
                    .clicked()
                {
                    self.filter = Some(i);
                }
            }
        });
        old != self.filter
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(site: &str, path: &str) -> Batch {
        Batch {
            url: site.into(),
            name: site.into(),
            items: Ok(vec![Book {
                url: path.into(),
                source: site.into(),
                ..Default::default()
            }]),
        }
    }

    #[test]
    fn exact_reindexes_existing_and_incoming_books() {
        let mut r = Results {
            key: normalized("第九特区"),
            priority: "a".into(),
            ..Default::default()
        };
        let hit = |site: &str, title: &str, author: &str| {
            let mut b = batch(site, title);
            let book = &mut b.items.as_mut().unwrap()[0];
            book.title = title.to_owned();
            book.author = author.to_owned();
            b
        };
        r.append(hit("b", "第九帝国", "乙"));
        r.append(hit("c", " 《第九特区》 ", "丙"));
        r.filter = Some(0);
        r.set_exact(true);
        assert_eq!(r.filter, None);
        assert_eq!(r.order, ["c"]);
        r.append(hit("a", "第九特区", "甲"));
        r.append(hit("a", "第九特区后传", "甲"));
        r.append(hit("d", "书名", "第九特区"));
        assert_eq!(r.len(), 3);
        assert_eq!(r.order, ["a", "c", "d"]);
        assert_eq!(r.indices["a"].len(), 1);
        assert_eq!(r.book(0).title, "第九特区");
        r.set_exact(false);
        assert_eq!(r.len(), 5);
        assert_eq!(r.indices["a"].len(), 2);
        assert_eq!(normalized(" AbC "), normalized("abc"));
    }

    #[test]
    fn large_queue_prioritizes_current_and_pages_only_hits() {
        let mut sources: Vec<_> = (0..1700)
            .map(|i| serde_json::json!({"bookSourceUrl":i.to_string(),"searchUrl":"search"}))
            .collect();
        sources.push(sources[1].clone());
        sources.push(
            serde_json::json!({"bookSourceUrl":"disabled","enabled":false,"searchUrl":"search"}),
        );
        sources.push(
            serde_json::json!({"bookSourceUrl":"comic","bookSourceType":2,"searchUrl":"search"}),
        );
        let mut r = Results::default();
        let queue = r.select(&sources, "1699", true, 1);
        assert_eq!(queue.len(), 1700);
        assert_eq!(queue[0], sources[1699]);
        assert_eq!(queue[1], sources[0]);
        assert_eq!(r.select(&sources, "2", false, 1), vec![sources[2].clone()]);
        r.append(batch("1", "book"));
        assert_eq!(
            r.select(&sources, "1699", true, 2),
            vec![sources[1].clone()]
        );
    }

    #[test]
    fn late_current_preserves_filter_and_duplicate_pages_stop() {
        let mut r = Results {
            priority: "a".into(),
            ..Default::default()
        };
        r.append(batch("b", "same"));
        r.filter = Some(0);
        r.append(batch("a", "same"));
        assert_eq!(r.book(0).source, "b");
        assert_eq!(r.order, ["a", "b"]);
        r.filter = None;
        assert_eq!(r.book(0).source, "a");
        r.next.clear();
        r.append(batch("a", "same"));
        assert!(r.next.is_empty());
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn results_arrive_before_disconnect_and_cancel_detaches_old_sender() {
        let (tx, rx) = mpsc::sync_channel(2);
        let stop = Arc::new(AtomicBool::new(false));
        let mut r = Results {
            run: Some(Run {
                rx,
                stop: stop.clone(),
            }),
            total: 2,
            ..Default::default()
        };
        tx.send(batch("a", "1")).unwrap();
        assert_eq!(r.poll(&egui::Context::default()), None);
        assert_eq!(r.len(), 1);
        r.run = None;
        assert!(stop.load(Ordering::Relaxed));
        assert!(tx.send(batch("b", "2")).is_err());
        assert_eq!(r.len(), 1);
    }
}
