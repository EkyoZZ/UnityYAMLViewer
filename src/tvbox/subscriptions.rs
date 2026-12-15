//! Project-owned subscriptions; enabled sources merge into one namespaced catalog.
use super::*;
use sha2::{Digest, Sha256};
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Subscription {
    pub id: String,
    pub name: String,
    pub source: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default = "enabled_default")]
    pub enabled: bool,
    #[serde(default)]
    pub legacy: bool,
}
fn enabled_default() -> bool {
    true
}
fn default_kind() -> String {
    "catpaw".into()
}
impl Subscription {
    pub fn blank() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seed = format!(
            "{}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        Self {
            id: format!("{:x}", Sha256::digest(seed.as_bytes()))[..16].to_owned(),
            name: String::new(),
            source: String::new(),
            kind: default_kind(),
            enabled: true,
            legacy: false,
        }
    }
    pub fn key(&self, site: &str) -> String {
        if self.legacy {
            site.to_owned()
        } else {
            format!("{}:{site}", self.id)
        }
    }
}
pub(super) fn migrate(doc: &mut Document) {
    if !doc.subscriptions_initialized && doc.subscriptions.is_empty() && !doc.source.is_empty() {
        doc.subscriptions.push(Subscription {
            id: "legacy".into(),
            name: doc.title.clone(),
            source: doc.source.clone(),
            kind: default_kind(),
            enabled: true,
            legacy: true,
        });
    }
    doc.subscriptions_initialized = true;
}
pub(super) fn valid_source(kind: &str, value: &str) -> bool {
    if let Ok(url) = reqwest::Url::parse(value) {
        if matches!(url.scheme(), "http" | "https") && url.host_str().is_some() {
            return true;
        }
    }
    let path = Path::new(value);
    if kind == "cms" {
        return path.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
    }
    path.is_file()
        && matches!(
            path.extension()
                .and_then(|v| v.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("js" | "cjs" | "md5")
        )
}
pub(super) fn service_key(source: &Subscription) -> String {
    format!("{}\n{}", source.id, source.source)
}
pub(super) fn cache_key(source: &Subscription) -> String {
    if source.legacy {
        source.source.clone()
    } else {
        format!("subscription:{}:{}", source.id, source.source)
    }
}
pub(super) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
}

pub(super) fn due(doc: &Document, at: u64, attempts:&HashMap<String,u64>) -> Option<String> {
    if !doc.auto_refresh {return None}
    let hours = doc.refresh_hours;
    doc.subscriptions.iter().filter(|s| s.enabled && !s.source.trim().is_empty())
        .filter_map(|s| {
            if attempts.get(&s.id).is_some_and(|last|at.saturating_sub(*last)<600){return None}
            let last = *doc.subscription_times.get(&cache_key(s))?;
            (at.saturating_sub(last) >= u64::from(hours.max(1))*3600).then_some((last,s))
        }).min_by_key(|(last,_)| *last).map(|(_,s)| s.id.clone())
}

pub(super) fn prune_times(doc: &mut Document) {
    let keys: std::collections::HashSet<_> = doc.subscriptions.iter().map(cache_key).collect();
    doc.subscription_times.retain(|key,_| keys.contains(key));
}
pub(super) struct Loaded {
    pub times: HashMap<String,u64>,
    pub services: HashMap<String, ServiceLease>,
    pub sites: Vec<Site>,
    pub all: Vec<Site>,
    pub snapshots: HashMap<String, Vec<stations::CachedSite>>,
    pub status: HashMap<String, String>,
    pub warnings: Vec<String>,
}
pub(super) struct Refresh {
    pub id: String,
    pub all: Vec<Site>,
    pub status: HashMap<String, String>,
}
pub(super) fn load(
    doc: &Document,
    existing: &HashMap<String, ServiceLease>,
    refresh: Option<&Refresh>,
    cache_first: bool,
    project: &Path,
    node: &Path,
    cancel: &AtomicBool,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<Loaded, String> {
    let sources: Vec<_> = doc
        .subscriptions
        .iter()
        .filter(|source| source.enabled && !source.source.trim().is_empty())
        .cloned()
        .collect();
    if sources.len() > 16 {
        return Err(tr("最多同时启用 16 条订阅").into());
    }
    let mut results = Vec::new();
    // Bounded parallel service startup; existing services stay alive until the
    // replacement catalog has been returned to the UI and committed.
    for chunk in sources.chunks(3) {
        std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|source| {
                    scope.spawn(move || {
                        if cancel.load(Ordering::Relaxed) {
                            return (source.clone(), Err("Cancelled".to_owned()));
                        }
                        let key = service_key(source);
                        let old = existing.get(&key);
                        let result = (|| {
                            // A targeted refresh must not wait for a broken
                            // sibling /config or download unrelated CMS lists.
                            if let Some(previous) = refresh.filter(|r| r.id != source.id) {
                                let all = previous.all.iter().filter(|site|
                                    site.subscription == source.id && site.source_url == source.source
                                ).cloned().collect();
                                return Ok((key, old.cloned(), all, None));
                            }
                            if source.kind == "cms" {
                                let cached = doc.site_cache.get(&cache_key(source))
                                    .map(|sites| stations::restore_cms(sites)).unwrap_or_default();
                                let (mut all, warning) = if cache_first && !cached.is_empty() {
                                    (cached,None)
                                } else { match cms::load(source) {
                                    Ok(loaded) => loaded,
                                    Err(error) => {
                                        if cached.is_empty() {
                                            return Err(error);
                                        }
                                        (cached, Some(error))
                                    }
                                }};
                                for site in &mut all {
                                    site.subscription = source.id.clone();
                                    site.source_url = source.source.clone();
                                    if let Some(enabled) = doc.site_enabled.get(&site.key) {
                                        site.enabled = *enabled;
                                    }
                                }
                                return Ok((key, None, all, warning));
                            }
                            let mut warning = None;
                            let lease = {
                                match runtime::Service::start(
                                    &source.source,
                                    project,
                                    if source.legacy { "" } else { &source.id },
                                    node,
                                    cache_first,
                                    cancel,
                                    progress,
                                ) {
                                    Ok(service) => {
                                        if let Some(previous) = old {
                                            service.remember_previous(&previous._inner);
                                        }
                                        // A verified service started from cache is a new, usable process.
                                        // Keeping the old lease here defeats recovery from a wedged adapter.
                                        if service.offline { warning=Some(tr("订阅更新失败，正在使用上次可用缓存").to_owned()); }
                                        ServiceLease { _inner: Arc::new(service) }
                                    },
                                    Err(error) => {
                                        if let Some(old) = old {
                                            warning = Some(error);
                                            old.clone()
                                        } else {
                                            return Err(error);
                                        }
                                    }
                                }
                            };
                            let previous = doc
                                .site_cache
                                .get(&cache_key(source))
                                .cloned()
                                .unwrap_or_default();
                            let base = lease._inner.base();
                            let mut fresh = match runtime::config(&base)
                                .and_then(|config| parse_sites(&config, &base, true))
                            {
                                Ok(sites) => sites,
                                Err(error) if !previous.is_empty() => {
                                    warning = Some(error);
                                    Vec::new()
                                }
                                Err(error) => return Err(error),
                            };
                            for site in &mut fresh {
                                site.key = source.key(&site.key);
                            }
                            let mut all = stations::merge(&previous, fresh, &base);
                            for site in &mut all {
                                site.subscription = source.id.clone();
                                site.source_url = source.source.clone();
                                site.lease = Some(lease.clone());
                                if let Some(enabled) = doc.site_enabled.get(&site.key) {
                                    site.enabled = *enabled;
                                }
                            }
                            Ok((key, Some(lease), all, warning))
                        })();
                        (source.clone(), result)
                    })
                })
                .collect();
            for handle in handles {
                if let Ok(result) = handle.join() {
                    results.push(result);
                }
            }
        });
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelled".into());
        }
    }
    let mut loaded = Loaded {
        times: HashMap::new(),
        services: HashMap::new(),
        sites: Vec::new(),
        all: Vec::new(),
        snapshots: HashMap::new(),
        status: HashMap::new(),
        warnings: Vec::new(),
    };
    let mut successful = 0;
    for (source, result) in results {
        match result {
            Ok((key, lease, all, warning)) => {
                if let Some(previous) = refresh.filter(|r| r.id != source.id) {
                    if let Some(status) = previous.status.get(&source.id) {
                        loaded.status.insert(source.id, status.clone());
                    }
                    loaded.sites.extend(all.iter().filter(|site| site.enabled).cloned());
                    loaded.all.extend(all);
                    if let Some(lease) = lease { loaded.services.insert(key, lease); }
                    continue;
                }
                successful += 1;
                let id = cache_key(&source);
                // Establish a baseline for older projects once. Reopening a
                // cached subscription must not postpone its next update.
                let restored = lease.as_ref().map_or_else(
                    || all.iter().all(|site| site.retained),
                    |lease| lease._inner.from_cache,
                );
                if warning.is_none() && !all.is_empty() &&
                    (!restored || !doc.subscription_times.contains_key(&id)) {
                    loaded.times.insert(id,now());
                }
                let base = lease
                    .as_ref()
                    .map(|lease| lease._inner.base())
                    .unwrap_or_default();
                loaded
                    .snapshots
                    .insert(cache_key(&source), stations::snapshot(&all, &base));
                let status = if lease.as_ref().is_some_and(|lease| lease._inner.offline) {
                    tr("订阅更新失败，正在使用上次可用缓存")
                } else {
                    tr("已加载")
                };
                loaded.status.insert(
                    source.id.clone(),
                    warning.clone().unwrap_or_else(|| status.to_owned()),
                );
                if let Some(warning) = warning {
                    loaded.warnings.push(format!("{}: {warning}", source.name));
                }
                loaded
                    .sites
                    .extend(all.iter().filter(|site| site.enabled).cloned());
                loaded.all.extend(all);
                if let Some(lease) = lease {
                    loaded.services.insert(key, lease);
                }
            }
            Err(error) => {
                loaded.status.insert(source.id.clone(), error.clone());
                loaded.warnings.push(format!("{}: {error}", source.name));
            }
        }
    }
    if !sources.is_empty() && successful == 0 {
        return Err(loaded.warnings.join("\n"));
    }
    Ok(loaded)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subscription_schedule_and_manual_refresh() {
        let mut source=Subscription::blank();
        source.kind="cms".into();
        source.enabled=true;
        source.source=std::env::temp_dir().join(format!("tvbox-cache-{}.json",std::process::id())).to_string_lossy().into_owned();
        let mut doc=Document{subscriptions:vec![source.clone()],..Default::default()};
        let read=|doc:&Document,cache|load(doc,&HashMap::new(),None,cache,Path::new(""),Path::new(""),&AtomicBool::new(false),&|_|{}).unwrap();
        let write=|name:&str|fs::write(&source.source,format!(r#"{{"sites":[{{"key":"a","name":"{name}","type":"cms","api":"https://example.invalid/provide/vod"}}]}}"#)).unwrap();
        write("first");
        let initial=read(&doc,true);
        doc.site_cache=initial.snapshots;
        doc.subscription_times=initial.times;
        let start=doc.subscription_times[&cache_key(&source)];
        write("second");
        let cached=read(&doc,true);
        let manual=read(&doc,false);
        fs::remove_file(&source.source).unwrap();
        assert_eq!(cached.all[0].name,"first");
        assert!(cached.times.is_empty());
        assert_eq!(manual.all[0].name,"second");
        assert_eq!(due(&doc,start+86399,&HashMap::new()),None);
        assert_eq!(due(&doc,start+86400,&HashMap::new()),Some(source.id.clone()));
        doc.auto_refresh=false;
        assert_eq!(due(&doc,start+86400,&HashMap::new()),None);
        doc.auto_refresh=true;
        doc.refresh_hours=2;
        assert_eq!(due(&doc,start+7200,&HashMap::new()),Some(source.id));
    }
    #[test]
    fn targeted_reconnect_keeps_other_subscriptions_and_their_status_without_loading_them() {
        let path = std::env::temp_dir().join(format!("utv-reconnect-{}.json", std::process::id()));
        let mut first = Subscription::blank();
        first.kind = "cms".into();
        first.source = path.to_string_lossy().into_owned();
        let mut other = Subscription::blank();
        other.kind = "cms".into();
        other.source = "missing-file".into();
        let retained = Site {
            key: other.key("cached"), subscription: other.id.clone(), source_url: other.source.clone(),
            kind: SiteKind::Cms, enabled: true, ..Default::default()
        };
        let refresh = Refresh {
            id: first.id.clone(), all: vec![retained.clone()],
            status: HashMap::from([(other.id.clone(), "previous".into())]),
        };
        let doc = Document { subscriptions: vec![first.clone(),other.clone()], ..Default::default() };
        fs::write(&path, r#"{"sites":[{"key":"target","type":"cms","api":"https://example.invalid/provide/vod"}]}"#).unwrap();
        let result = load(&doc, &HashMap::new(), Some(&refresh), true, &path, Path::new(""),
            &AtomicBool::new(false), &|_| {});
        fs::remove_file(path).unwrap();
        let loaded = result.unwrap();
        assert_eq!(loaded.sites.len(), 2);
        assert_eq!(loaded.sites[0].key, first.key("target"));
        assert_eq!(loaded.sites[1].key, retained.key);
        assert_eq!(loaded.status[&other.id], "previous");
        assert!(!loaded.snapshots.contains_key(&cache_key(&other)));
        assert!(loaded.warnings.is_empty());
    }
    #[test]
    fn source_switches_and_station_overrides_roundtrip_in_the_project() {
        let mut doc = Document::default();
        let mut first = Subscription::blank();
        first.name = "First".into();
        first.source = "https://one.invalid/index.js.md5".into();
        let mut second = Subscription::blank();
        second.source = "https://two.invalid/index.js.md5".into();
        second.enabled = false;
        doc.site_enabled.insert(first.key("demo"), false);
        doc.subscriptions = vec![first.clone(), second.clone()];
        let restored: Document =
            serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert_eq!(restored.subscriptions.len(), 2);
        assert!(restored.subscriptions[0].enabled);
        assert!(!restored.subscriptions[1].enabled);
        assert_eq!(restored.site_enabled.get(&first.key("demo")), Some(&false));
        assert!(!restored.site_enabled.contains_key(&second.key("demo")));
    }
    #[test]
    fn legacy_identity_survives_migration_and_other_sources_cannot_collide() {
        let mut doc = Document::default();
        doc.subscriptions_initialized = false;
        doc.source = "https://one.invalid/index.js.md5".into();
        migrate(&mut doc);
        assert_eq!(doc.subscriptions.len(), 1);
        assert_eq!(doc.subscriptions[0].key("demo"), "demo");
        let mut second = Subscription::blank();
        second.id = "second".into();
        assert_eq!(second.key("demo"), "second:demo");
        second.source = doc.source.clone();
        assert_ne!(cache_key(&second), cache_key(&doc.subscriptions[0]));
        doc.subscriptions.clear();
        migrate(&mut doc);
        assert!(doc.subscriptions.is_empty());
    }
}
