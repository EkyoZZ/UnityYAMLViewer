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
fn cache_key(source: &Subscription) -> String {
    if source.legacy {
        source.source.clone()
    } else {
        format!("subscription:{}:{}", source.id, source.source)
    }
}
pub(super) struct Loaded {
    pub services: HashMap<String, ServiceLease>,
    pub sites: Vec<Site>,
    pub all: Vec<Site>,
    pub snapshots: HashMap<String, Vec<stations::CachedSite>>,
    pub status: HashMap<String, String>,
    pub warnings: Vec<String>,
}
pub(super) fn load(
    doc: &Document,
    existing: &HashMap<String, ServiceLease>,
    refresh: Option<&str>,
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
                        let reuse = refresh.is_some_and(|id| id != source.id) && old.is_some();
                        let result = (|| {
                            if source.kind == "cms" {
                                let (mut all, warning) = match cms::load(source) {
                                    Ok(loaded) => loaded,
                                    Err(error) => {
                                        let cached = stations::restore_cms(
                                            &doc.site_cache
                                                .get(&cache_key(source))
                                                .cloned()
                                                .unwrap_or_default(),
                                        );
                                        if cached.is_empty() {
                                            return Err(error);
                                        }
                                        (cached, Some(error))
                                    }
                                };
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
                            let lease = if reuse {
                                old.unwrap().clone()
                            } else {
                                match runtime::Service::start(
                                    &source.source,
                                    project,
                                    if source.legacy { "" } else { &source.id },
                                    node,
                                    cancel,
                                    progress,
                                ) {
                                    Ok(service) if service.offline && old.is_some() => {
                                        warning = Some(
                                            tr("订阅更新失败，正在使用上次可用缓存").to_owned(),
                                        );
                                        old.unwrap().clone()
                                    }
                                    Ok(service) => ServiceLease {
                                        _inner: Arc::new(service),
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
                            let mut fresh = match runtime::config(&lease._inner)
                                .and_then(|config| parse_sites(&config, &lease._inner.base, true))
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
                            let mut all = stations::merge(&previous, fresh, &lease._inner.base);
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
                successful += 1;
                let base = lease
                    .as_ref()
                    .map(|lease| lease._inner.base.as_str())
                    .unwrap_or("");
                loaded
                    .snapshots
                    .insert(cache_key(&source), stations::snapshot(&all, base));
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
