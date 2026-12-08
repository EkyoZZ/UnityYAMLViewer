use super::*;
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Snapshot {
    pub source: String,
    pub base: String,
    pub state: BrowseState,
    pub classes: Vec<(String, String)>,
    #[serde(default)]
    pub filter_definitions: Value,
    pub total_pages: u32,
    #[serde(default)]
    pub end_confirmed: bool,
    pub chunks: BTreeMap<u32, Vec<Movie>>,
    pub scroll: f32,
}
impl Snapshot {
    pub fn list(&self) -> Vec<Movie> {
        let mut known = HashSet::new();
        self.chunks
            .values()
            .flatten()
            .filter(|movie| known.insert(movie_key(movie)))
            .cloned()
            .collect()
    }
    pub fn rebase(&mut self, base: &str) {
        if self.base.is_empty() || base.is_empty() || self.base == base {
            return;
        }
        for movie in self.chunks.values_mut().flatten() {
            if let Some(tail) = movie.vod_pic.strip_prefix(&self.base) {
                movie.vod_pic = format!("{base}{tail}");
            }
        }
        self.base = base.into();
    }
}
pub(super) fn key(source: &str, state: &BrowseState) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&(
                "site-owned-metadata-v2",
                source,
                &state.site,
                &state.category,
                &state.extend,
                state.search,
                if state.search {
                    state.query.as_str()
                } else {
                    ""
                }
            ))
            .unwrap()
        )
    )
}
pub(super) struct Store {
    root: PathBuf,
    memory: VecDeque<(String, Snapshot, usize)>,
}
impl Store {
    #[cfg(test)]
    pub fn test(root: PathBuf) -> Self {
        Self {
            root,
            memory: VecDeque::new(),
        }
    }
    pub fn new(project: &Path) -> Self {
        use sha2::{Digest, Sha256};
        let project = fs::canonicalize(project).unwrap_or_else(|_| project.to_owned());
        Self {
            root: if cfg!(test){project.parent().unwrap_or_else(||Path::new(".")).join(".catalog-test")}else{crate::app_cache::network_root()
                .join("tvbox-catalog")
                .join(format!(
                    "{:x}",
                    Sha256::digest(project.to_string_lossy().as_bytes())
                ))},
            memory: VecDeque::new(),
        }
    }
    pub fn get(&mut self, source: &str, state: &BrowseState) -> Option<Snapshot> {
        let key = key(source, state);
        if let Some(index) = self.memory.iter().position(|(entry, _, _)| entry == &key) {
            let entry = self.memory.remove(index)?;
            let snapshot = entry.1.clone();
            self.memory.push_front(entry);
            return Some(snapshot);
        }
        let path = self.root.join(format!("{key}.json"));
        if fs::metadata(&path).ok()?.len() > 8 * 1024 * 1024 {
            return None;
        }
        let bytes = fs::read(path).ok()?;
        let snapshot: Snapshot = serde_json::from_slice(&bytes).ok()?;
        if snapshot.source != source || key != self::key(&snapshot.source, &snapshot.state) {
            return None;
        }
        self.remember(key, snapshot.clone(), bytes.len());
        Some(snapshot)
    }
    fn remember(&mut self, key: String, snapshot: Snapshot, bytes: usize) {
        self.memory.retain(|(entry, _, _)| entry != &key);
        self.memory.push_front((key, snapshot, bytes));
        while self.memory.len() > 16
            || self.memory.iter().map(|entry| entry.2).sum::<usize>() > 24 * 1024 * 1024
        {
            self.memory.pop_back();
        }
    }
    pub fn put(&mut self, mut snapshot: Snapshot) {
        if snapshot.chunks.values().map(Vec::len).sum::<usize>() > 4000 {
            return;
        }
        for movie in snapshot.chunks.values_mut().flatten() {
            *movie = card_movie(movie);
        }
        let key = key(&snapshot.source, &snapshot.state);
        let Ok(bytes) = serde_json::to_vec(&snapshot) else {
            return;
        };
        if bytes.len() > 8 * 1024 * 1024 {
            return;
        }
        self.remember(key.clone(), snapshot, bytes.len());
        if fs::create_dir_all(&self.root).is_err() {
            return;
        }
        let path = self.root.join(format!("{key}.json"));
        let temporary = self.root.join(format!("{key}.tmp"));
        if fs::write(&temporary, bytes).is_ok() {
            let _ = crate::playlist::replace(&temporary, &path);
        }
        let _ = fs::remove_file(temporary);
        self.prune();
    }
    fn prune(&self) {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return;
        };
        let mut entries: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let stem = path.file_stem()?.to_str()?;
                if path.extension()?.to_str()? != "json"
                    || stem.len() != 64
                    || !stem.bytes().all(|c| c.is_ascii_hexdigit())
                    || !entry.file_type().ok()?.is_file()
                {
                    return None;
                }
                let meta = entry.metadata().ok()?;
                Some((path, meta.len(), meta.modified().ok()?))
            })
            .collect();
        entries.sort_by_key(|(_, _, time)| *time);
        let mut total: u64 = entries.iter().map(|(_, len, _)| len).sum();
        let mut count = entries.len();
        for (path, len, _) in entries {
            if count <= 32 && total <= 64 * 1024 * 1024 {
                break;
            }
            if fs::remove_file(path).is_ok() {
                total = total.saturating_sub(len);
                count -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Snapshot {
        Snapshot {
            source: "https://source.example/js.md5".into(),
            base: "http://127.0.0.1:1234".into(),
            state: BrowseState {
                site: "a".into(),
                category: "tv".into(),
                page: 2,
                query: String::new(),
                search: false,
                extend: HashMap::new(),
            },
            classes: vec![("tv".into(), "Series".into())],
            filter_definitions: Value::Null,
            total_pages: 8,
            end_confirmed: false,
            chunks: BTreeMap::from([
                (
                    1,
                    vec![Movie {
                        recommendation: true,
                        vod_id: "a".into(),
                        vod_name: "A".into(),
                        vod_pic: "http://127.0.0.1:1234/imageProxy?url=x".into(),
                        vod_play_url: "one$https://example.org/1#two$https://example.org/2".into(),
                        ..Default::default()
                    }],
                ),
                (
                    2,
                    vec![
                        Movie {
                            vod_id: "a".into(),
                            ..Default::default()
                        },
                        Movie {
                            vod_id: "b".into(),
                            vod_name: "B".into(),
                            ..Default::default()
                        },
                    ],
                ),
            ]),
            scroll: 321.0,
        }
    }
    #[test]
    fn legacy_metadata_cache_keys_are_not_reused(){
        use sha2::{Digest,Sha256};
        let snapshot=fixture();let state=&snapshot.state;
        let old=format!("{:x}",Sha256::digest(serde_json::to_vec(&(&snapshot.source,&state.site,&state.category,&state.extend,state.search,if state.search{state.query.as_str()}else{""})).unwrap()));
        assert_ne!(key(&snapshot.source,state),old);
    }
    #[test]
    fn persisted_catalog_restores_loaded_pages_and_scroll_without_playback_urls() {
        let directory = std::env::temp_dir().join(format!(
            "utvbox-catalog-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut store = Store::test(directory.clone());
        let original = fixture();
        store.put(original.clone());
        drop(store);
        let mut store = Store::test(directory.clone());
        let mut restored = store.get(&original.source, &original.state).unwrap();
        assert_eq!(restored.list().len(), 2);
        assert_eq!(restored.scroll, 321.0);
        assert_eq!(restored.state.page, 2);
        assert!(restored.chunks[&1][0].recommendation);
        assert_eq!(restored.chunks[&1][0].vod_play_url, "#");
        restored.rebase("http://127.0.0.1:5678");
        assert_eq!(
            restored.chunks[&1][0].vod_pic,
            "http://127.0.0.1:5678/imageProxy?url=x"
        );
        assert!(
            store
                .get("https://other.example/js.md5", &original.state)
                .is_none()
        );
        assert_eq!(directory.parent(), Some(std::env::temp_dir().as_path()));
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn memory_cache_enforces_both_view_count_and_byte_budget() {
        let mut store = Store::test(PathBuf::new());
        for index in 0..20 {
            store.remember(index.to_string(), fixture(), 1);
        }
        assert_eq!(store.memory.len(), 16);
        assert_eq!(store.memory.front().unwrap().0, "19");
        for index in 20..25 {
            store.remember(index.to_string(), fixture(), 8 * 1024 * 1024);
        }
        assert_eq!(store.memory.len(), 3);
        assert_eq!(
            store.memory.iter().map(|entry| entry.2).sum::<usize>(),
            24 * 1024 * 1024
        );
    }
    #[test]
    fn catalog_keys_isolate_sources_sites_and_categories_but_keep_all_loaded_pages_together() {
        let state = BrowseState {
            site: "a".into(),
            category: "tv".into(),
            page: 1,
            query: String::new(),
            search: false,
            extend: HashMap::new(),
        };
        let mut other = state.clone();
        other.page = 5;
        assert_eq!(key("source", &state), key("source", &other));
        other.category = "movie".into();
        assert_ne!(key("source", &state), key("source", &other));
        other = state.clone();
        other.site = "b".into();
        assert_ne!(key("source", &state), key("source", &other));
        assert_ne!(key("source", &state), key("another", &state));
    }
}
