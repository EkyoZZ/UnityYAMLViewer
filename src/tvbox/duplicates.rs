//! Verify apparent duplicates off the UI thread; never merge by title alone.
use super::*;
use sha2::{Digest, Sha256};

#[derive(Clone, Hash, PartialEq, Eq)]
struct Identity {
    id: String,
    name: String,
    poster: String,
    feed: String,
}
impl Identity {
    fn of(movie: &Movie) -> Self {
        Self {
            id: movie.vod_id.clone(),
            name: movie.vod_name.clone(),
            poster: movie.vod_pic.clone(),
            feed: movie.feed_site.clone(),
        }
    }
}
fn playlist(movie: &Movie) -> Option<String> {
    // '#' is the lightweight card-cache placeholder, not a playlist.
    if movie.vod_play_url.trim().is_empty() || movie.vod_play_url == "#" {
        return None;
    }
    if movie.vod_play_url.split("$$$").any(|line| {
        line.split('#').any(|entry| {
            entry.trim().is_empty()
                || entry
                    .split_once('$')
                    .is_some_and(|(_, url)| url.trim().is_empty())
        })
    }) {
        return None;
    }
    Some(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(&movie.vod_play_from, &movie.vod_play_url)).ok()?)
    ))
}
fn verified(identity: &Identity, movie: &Movie) -> Option<String> {
    if movie.vod_id != identity.id
        || movie.vod_name != identity.name
        || movie.vod_pic != identity.poster
    {
        return None;
    }
    playlist(movie)
}
struct Job {
    rx: mpsc::Receiver<Vec<(Identity, Option<String>)>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub(super) struct State {
    scope: Option<(String, BrowseState)>,
    dirty: bool,
    scan: bool,
    items: Vec<Movie>,
    checked: HashMap<Identity, Option<String>>,
    job: Option<Job>,
}
impl State {
    pub fn invalidate(&mut self, refresh: bool) {
        self.dirty = true;
        self.scan = true;
        if refresh {
            self.checked.clear();
            self.job = None;
        }
    }
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        site: &Site,
        state: &BrowseState,
        items: impl FnOnce() -> Vec<Movie>,
    ) -> Option<Vec<Movie>> {
        let api = format!("{}\n{}", site.source_url, site.api);
        if self
            .scope
            .as_ref()
            .is_none_or(|(old_api, old)| old_api != &api || !same_catalog(old, state))
        {
            *self = Self {
                scope: Some((api, state.clone())),
                dirty: true,
                ..Default::default()
            };
        }
        let mut changed = self.dirty;
        if self.dirty {
            self.items = items();
            self.dirty = false;
            self.scan = true;
            let live: HashSet<_> = self.items.iter().map(Identity::of).collect();
            self.checked.retain(|identity, _| live.contains(identity));
        }
        if let Some(result) = self.job.as_ref().and_then(|job| job.rx.try_recv().ok()) {
            self.job = None;
            self.scan = true;
            let live: HashSet<_> = self.items.iter().map(Identity::of).collect();
            for (identity, signature) in result {
                if live.contains(&identity) {
                    self.checked.insert(identity, signature);
                }
            }
            changed = true;
        }
        if self.job.is_none() && self.scan {
            self.scan = false;
            let mut groups: HashMap<(&str, &str), HashSet<&str>> = HashMap::new();
            for movie in &self.items {
                if movie.recommendation
                    || (!movie.feed_site.is_empty() && movie.feed_site != site.key)
                    || movie.vod_id.is_empty()
                    || movie.vod_name.is_empty()
                    || movie.vod_pic.is_empty()
                {
                    continue;
                }
                groups
                    .entry((&movie.vod_name, &movie.vod_pic))
                    .or_default()
                    .insert(&movie.vod_id);
            }
            let mut batch = Vec::new();
            for movie in &self.items {
                if movie.recommendation
                    || (!movie.feed_site.is_empty() && movie.feed_site != site.key)
                    || groups
                        .get(&(movie.vod_name.as_str(), movie.vod_pic.as_str()))
                        .is_none_or(|ids| ids.len() < 2)
                {
                    continue;
                }
                let identity = Identity::of(movie);
                if self.checked.contains_key(&identity) {
                    continue;
                }
                self.checked.insert(identity.clone(), None);
                if let Some(signature) = playlist(movie) {
                    self.checked.insert(identity, Some(signature));
                    changed = true;
                } else {
                    batch.push(identity);
                    if batch.len() == 4 {
                        break;
                    }
                }
            }
            if !batch.is_empty() {
                let (tx, rx) = mpsc::channel();
                let cancel = Arc::new(AtomicBool::new(false));
                self.job = Some(Job {
                    rx,
                    cancel: cancel.clone(),
                });
                let site = site.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let result = std::thread::scope(|scope| {
                        let handles: Vec<_> = batch
                            .into_iter()
                            .map(|identity| {
                                let site = &site;
                                let cancel = &cancel;
                                scope.spawn(move || {
                                    let signature = if cancel.load(Ordering::Relaxed) {
                                        None
                                    } else {
                                        site.request(
                                            "detail",
                                            &json!({"id":identity.id,"ids":[identity.id]}),
                                            5,
                                        )
                                        .ok()
                                        .and_then(|value| movies(&value).ok())
                                        .and_then(|movies| {
                                            movies
                                                .into_iter()
                                                .find(|movie| movie.vod_id == identity.id)
                                        })
                                        .and_then(|movie| verified(&identity, &movie))
                                    };
                                    (identity, signature)
                                })
                            })
                            .collect();
                        handles
                            .into_iter()
                            .filter_map(|handle| handle.join().ok())
                            .collect()
                    });
                    let _ = tx.send(result);
                    ctx.request_repaint();
                });
            }
        }
        changed.then(|| self.visible())
    }
    fn visible(&self) -> Vec<Movie> {
        let mut ids = HashSet::new();
        let mut exact = HashSet::new();
        self.items
            .iter()
            .filter(|movie| {
                if !ids.insert((movie.feed_site.clone(), movie_key(movie))) {
                    return false;
                }
                let signature = self
                    .checked
                    .get(&Identity::of(movie))
                    .and_then(Option::as_ref);
                signature.is_none_or(|signature| {
                    exact.insert((
                        movie.feed_site.clone(),
                        movie.vod_name.clone(),
                        movie.vod_pic.clone(),
                        signature.clone(),
                    ))
                })
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn film(id: &str, url: &str) -> Movie {
        Movie {
            vod_id: id.into(),
            vod_name: "Film".into(),
            vod_pic: "https://example.invalid/poster.jpg".into(),
            vod_play_from: "HD".into(),
            vod_play_url: url.into(),
            ..Default::default()
        }
    }
    #[test]
    fn only_three_confirmed_identical_fields_hide_an_alias() {
        let a = film(
            "1",
            "EP1$https://example.invalid/1#EP2$https://example.invalid/2",
        );
        let b = film("2", &a.vod_play_url);
        let mut other = film("3", "EP1$https://example.invalid/different");
        let unknown = film("4", "#");
        let mut state = State::default();
        state.items = vec![a.clone(), b.clone(), other.clone(), unknown.clone()];
        for movie in [&a, &b, &other] {
            state.checked.insert(Identity::of(movie), playlist(movie));
        }
        assert_eq!(
            state
                .visible()
                .iter()
                .map(|movie| movie.vod_id.as_str())
                .collect::<Vec<_>>(),
            vec!["1", "3", "4"]
        );
        other.vod_play_from = "Different source".into();
        assert_ne!(playlist(&a), playlist(&other));
        let mut changed = b.clone();
        changed.vod_pic.push_str("?version=2");
        assert!(verified(&Identity::of(&b), &changed).is_none());
        changed = b.clone();
        changed.vod_name.push_str(" extended");
        assert!(verified(&Identity::of(&b), &changed).is_none());
        assert!(playlist(&unknown).is_none());
        assert!(playlist(&film("5", "EP1$")).is_none());
    }
    #[test]
    fn refresh_invalidates_confirmation_and_keeps_raw_records() {
        let a = film("1", "EP1$url");
        let b = film("2", "EP1$url");
        let mut state = State::default();
        state.items = vec![a.clone(), b.clone()];
        for movie in [&a, &b] {
            state.checked.insert(Identity::of(movie), playlist(movie));
        }
        assert_eq!(state.visible().len(), 1);
        assert_eq!(state.items.len(), 2);
        state.invalidate(true);
        assert_eq!(state.visible().len(), 2);
    }
}
