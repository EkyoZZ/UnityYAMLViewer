//! Visible posters first, bounded prefetch, and short row-level reveal batches.
use super::*;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
const CAPACITY: usize = 200;
const CONCURRENT: usize = 8;
const REVEAL_WAIT: Duration = Duration::from_millis(600);
const RETRY_DELAY: Duration = Duration::from_secs(60);
fn blurred_backdrop(image:egui::ColorImage)->egui::ColorImage{
    let bytes:Vec<u8>=image.pixels.iter().flat_map(|pixel|pixel.to_srgba_unmultiplied()).collect();
    let image=image::RgbaImage::from_raw(image.size[0] as u32,image.size[1] as u32,bytes).unwrap();
    let blurred=image::imageops::blur(&image,5.0);
    egui::ColorImage::from_rgba_unmultiplied([blurred.width() as usize,blurred.height() as usize],blurred.as_raw())
}

pub(crate) struct Posters {
    images: HashMap<String, Option<egui::TextureHandle>>,
    usage: HashMap<String, u64>,
    sequence: u64,
    pending: HashSet<String>,
    retry_after: HashMap<String, Instant>,
    queue: VecDeque<String>,
    batches: HashMap<Vec<String>, Instant>,
    tx: mpsc::Sender<(String, Option<egui::ColorImage>)>,
    rx: mpsc::Receiver<(String, Option<egui::ColorImage>)>,
    pub(super) active: usize,
    backdrops:HashMap<String,Option<egui::TextureHandle>>,
    backdrop_pending:Option<String>,
    backdrop_tx:mpsc::Sender<(String,Option<egui::ColorImage>)>,
    backdrop_rx:mpsc::Receiver<(String,Option<egui::ColorImage>)>,
}
impl Default for Posters {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        let (backdrop_tx,backdrop_rx)=mpsc::channel();
        Self {
            images: HashMap::new(),
            usage: HashMap::new(),
            sequence: 0,
            pending: HashSet::new(),
            retry_after: HashMap::new(),
            queue: VecDeque::new(),
            batches: HashMap::new(),
            tx,
            rx,
            active: 0,
            backdrops:HashMap::new(),backdrop_pending:None,backdrop_tx,backdrop_rx,
        }
    }
}
impl Posters {
    pub(super) fn retry_failed(&mut self) {
        self.expire_failures(None);
    }
    fn expire_failures(&mut self, now: Option<Instant>) {
        // A failed thumbnail uses the same placeholder as an in-flight one.
        // Keep pending jobs and successful textures when refreshing the view.
        self.retry_after.retain(|url, deadline| {
            if now.is_some_and(|now| now < *deadline) {
                return true;
            }
            if !self.pending.contains(url) && self.images.get(url).is_some_and(Option::is_none) {
                self.images.remove(url);
                self.usage.remove(url);
            }
            if self.backdrops.get(url).is_some_and(Option::is_none) {
                self.backdrops.remove(url);
            }
            false
        });
    }
    fn defer_retry(&mut self, ctx: &egui::Context, url: &str) {
        self.retry_after.insert(url.to_owned(), Instant::now() + RETRY_DELAY);
        ctx.request_repaint_after(RETRY_DELAY);
    }
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        self.expire_failures(Some(Instant::now()));
        while let Ok((url,image))=self.backdrop_rx.try_recv(){
            if self.backdrop_pending.as_deref()!=Some(&url){continue;}
            self.backdrop_pending=None;
            if image.is_none() { self.defer_retry(ctx, &url); }
            self.backdrops.insert(url.clone(),image.map(|image|ctx.load_texture("utvbox_blurred_backdrop",image,egui::TextureOptions::LINEAR)));
            while self.backdrops.len()>4{
                let oldest=self.backdrops.keys().filter(|key|**key!=url).min_by_key(|key|self.usage.get(*key).copied().unwrap_or(0)).cloned();
                if let Some(oldest)=oldest{self.backdrops.remove(&oldest);}else{break;}
            }
        }
        while let Ok((url, image)) = self.rx.try_recv() {
            if !self.pending.remove(&url) {
                continue;
            }
            self.active = self.active.saturating_sub(1);
            if image.is_none() {
                self.defer_retry(ctx, &url);
            }
            self.images.insert(
                url,
                image.map(|image| {
                    ctx.load_texture("utvbox_poster", image, egui::TextureOptions::LINEAR)
                }),
            );
        }
    }
    fn touch(&mut self, url: &str) {
        self.sequence = self.sequence.wrapping_add(1);
        self.usage.insert(url.to_owned(), self.sequence);
    }
    fn evict(&mut self) {
        if let Some(oldest) = self
            .usage
            .iter()
            .filter(|(key, _)| !self.pending.contains(*key))
            .min_by_key(|(_, age)| *age)
            .map(|(key, _)| key.clone())
        {
            self.images.remove(&oldest);
            self.backdrops.remove(&oldest);
            self.retry_after.remove(&oldest);
            self.usage.remove(&oldest);
        }
    }
    pub(crate) fn prune(&mut self) {
        self.batches.clear();
        while self.images.len() > CAPACITY {
            self.evict();
        }
    }
    pub(crate) fn prepare(&mut self, ctx: &egui::Context, urls: Vec<String>) {
        // Rebuild unsent work from the latest viewport. Scrolling away must not
        // leave hundreds of obsolete posters ahead of the newly visible row.
        self.queue.clear();
        let mut seen = HashSet::new();
        for url in urls.into_iter().filter(|url| !url.is_empty()) {
            if !seen.insert(url.clone()) {
                continue;
            }
            if self.images.contains_key(&url) {
                self.touch(&url);
            } else {
                self.queue.push_back(url);
            }
        }
        self.batches
            .retain(|_, time| time.elapsed() < Duration::from_secs(30));
        if self.batches.len() > 128 {
            self.batches.clear();
        }
        self.pump(ctx);
    }
    fn pump(&mut self, ctx: &egui::Context) {
        while self.active < CONCURRENT {
            let Some(url) = self.queue.pop_front() else {
                break;
            };
            if self.images.contains_key(&url) {
                continue;
            }
            if self.images.len() >= CAPACITY {
                self.evict();
            }
            self.images.insert(url.clone(), None);
            self.pending.insert(url.clone());
            self.touch(&url);
            self.active += 1;
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let image = runtime::poster(&url).ok();
                let _ = tx.send((url, image));
                ctx.request_repaint();
            });
        }
    }
    pub(crate) fn cached(&self,url:&str)->Option<&egui::TextureHandle>{self.images.get(url).and_then(Option::as_ref)}
    pub(crate) fn get(&mut self, ctx: &egui::Context, url: &str) -> Option<&egui::TextureHandle> {
        if !url.is_empty() {
            if self.images.contains_key(url) {
                self.touch(url);
            } else if !self.queue.iter().any(|queued| queued == url) {
                self.queue.push_front(url.to_owned());
            }
            self.pump(ctx);
        }
        self.images.get(url).and_then(Option::as_ref)
    }
    pub(crate) fn backdrop(&mut self,ctx:&egui::Context,url:&str)->Option<&egui::TextureHandle>{
        // Wait for the normal poster/cache so list loading stays unchanged.
        self.get(ctx,url)?;
        if !self.backdrops.contains_key(url)&&!self.retry_after.contains_key(url)&&self.backdrop_pending.is_none(){
            self.backdrop_pending=Some(url.to_owned());
            let url=url.to_owned();let tx=self.backdrop_tx.clone();let ctx=ctx.clone();
            std::thread::spawn(move||{
                let image=runtime::poster(&url).ok().map(blurred_backdrop);
                let _=tx.send((url,image));ctx.request_repaint();
            });
        }
        self.backdrops.get(url).and_then(Option::as_ref)
    }
    pub(super) fn row_ready(&mut self, ctx: &egui::Context, urls: Vec<String>) -> bool {
        self.row_ready_at(ctx, urls, Instant::now())
    }
    fn row_ready_at(&mut self, ctx: &egui::Context, urls: Vec<String>, now: Instant) -> bool {
        if urls.iter().all(|url| {
            url.is_empty() || (self.images.contains_key(url) && !self.pending.contains(url))
        }) {
            return true;
        }
        let started = *self.batches.entry(urls).or_insert(now);
        let elapsed = now.saturating_duration_since(started);
        if elapsed >= REVEAL_WAIT {
            return true;
        }
        ctx.request_repaint_after(REVEAL_WAIT - elapsed);
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poster_failure_expires_without_spinning_or_requesting_hidden_rows() {
        let ctx = egui::Context::default();
        let mut posters = Posters::default();
        posters.pending.insert("failed".into());
        posters.active = 1;
        posters.touch("failed");
        posters.tx.send(("failed".into(), None)).unwrap();
        posters.poll(&ctx);
        let deadline = posters.retry_after["failed"];
        posters.expire_failures(Some(deadline - Duration::from_millis(1)));
        assert!(posters.images.contains_key("failed"));
        posters.expire_failures(Some(deadline));
        assert!(!posters.images.contains_key("failed"));
        assert!(!posters.usage.contains_key("failed"));
        assert_eq!(posters.active, 0);
        assert!(posters.queue.is_empty());
        // Occupy the slots so prepare only enqueues work, with no network I/O.
        posters.active = CONCURRENT;
        posters.prepare(&ctx, vec!["failed".into()]);
        assert_eq!(posters.queue.front().map(String::as_str), Some("failed"));
    }
    #[test]
    fn manual_refresh_keeps_pending_and_successful_posters() {
        let ctx = egui::Context::default();
        let mut posters = Posters::default();
        posters.active = 3;
        for url in ["failed", "pending", "ok"] {
            posters.pending.insert(url.into());
            posters.images.insert(url.into(), None);
            posters.touch(url);
        }
        let image = egui::ColorImage::filled([1, 1], egui::Color32::WHITE);
        posters.tx.send(("ok".into(), Some(image))).unwrap();
        posters.tx.send(("failed".into(), None)).unwrap();
        posters.backdrop_pending = Some("ok".into());
        posters.backdrop_tx.send(("ok".into(), None)).unwrap();
        posters.poll(&ctx);
        posters.retry_failed();
        assert!(posters.retry_after.is_empty());
        assert!(posters.cached("ok").is_some());
        assert!(!posters.backdrops.contains_key("ok"));
        assert!(!posters.images.contains_key("failed"));
        assert!(posters.images.contains_key("pending"));
        assert!(posters.pending.contains("pending"));
        assert_eq!(posters.active, 1);
    }
    #[test]
    fn row_reveals_together_but_one_failed_or_slow_poster_cannot_hold_it_forever() {
        let ctx = egui::Context::default();
        let mut posters = Posters::default();
        let now = Instant::now();
        let urls = vec!["a".to_owned(), "b".to_owned()];
        posters.images.insert("a".into(), None);
        posters.images.insert("b".into(), None);
        posters.pending.insert("b".into());
        assert!(!posters.row_ready_at(&ctx, urls.clone(), now));
        assert!(posters.row_ready_at(&ctx, urls.clone(), now + REVEAL_WAIT));
        posters.pending.clear();
        assert!(posters.row_ready_at(&ctx, urls, now));
    }
    #[test]
    fn latest_viewport_replaces_unsent_work_and_deduplicates_urls() {
        let ctx = egui::Context::default();
        let mut posters = Posters::default();
        posters.active = CONCURRENT;
        posters.queue.push_back("obsolete".into());
        posters.prepare(
            &ctx,
            vec!["visible".into(), "visible".into(), "next-row".into()],
        );
        assert_eq!(
            posters.queue.iter().map(String::as_str).collect::<Vec<_>>(),
            ["visible", "next-row"]
        );
        posters.prepare(&ctx, vec!["new-view".into()]);
        assert_eq!(posters.queue.front().unwrap(), "new-view");
    }
    #[test]
    fn pending_downloads_survive_lru_eviction_and_results_are_counted_once() {
        let ctx = egui::Context::default();
        let mut posters = Posters::default();
        posters.images.insert("pending".into(), None);
        posters.touch("pending");
        posters.pending.insert("pending".into());
        posters.images.insert("old".into(), None);
        posters.touch("old");
        posters.evict();
        assert!(posters.images.contains_key("pending"));
        assert!(!posters.images.contains_key("old"));
        posters.active = 1;
        posters.tx.send(("pending".into(), None)).unwrap();
        posters.tx.send(("pending".into(), None)).unwrap();
        posters.poll(&ctx);
        assert_eq!(posters.active, 0);
        assert!(posters.pending.is_empty());
    }
}
