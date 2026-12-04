use super::*;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct CachedSite {
    key: String,
    name: String,
    api: String,
    base: String,
    ext: Value,
    searchable: bool,
}
pub(super) fn snapshot(sites: &[Site], base: &str) -> Vec<CachedSite> {
    sites
        .iter()
        .filter_map(|site| {
            let url = reqwest::Url::parse(&site.api).ok()?;
            let path = format!(
                "{}{}",
                url.path(),
                url.query().map(|q| format!("?{q}")).unwrap_or_default()
            );
            Some(CachedSite {
                key: site.key.clone(),
                name: site.name.clone(),
                api: path,
                base: base.into(),
                ext: site.ext.clone(),
                searchable: site.searchable,
            })
        })
        .collect()
}
fn rebase(value: &Value, old: &str, new: &str) -> Value {
    match value {
        Value::String(text) => Value::String(
            text.strip_prefix(old)
                .map(|tail| format!("{new}{tail}"))
                .unwrap_or_else(|| text.clone()),
        ),
        Value::Array(values) => {
            Value::Array(values.iter().map(|value| rebase(value, old, new)).collect())
        }
        Value::Object(values) => Value::Object(
            values
                .iter()
                .map(|(key, value)| (key.clone(), rebase(value, old, new)))
                .collect(),
        ),
        _ => value.clone(),
    }
}
pub(super) fn merge(previous: &[CachedSite], fresh: Vec<Site>, base: &str) -> Vec<Site> {
    let order: Vec<_> = fresh.iter().map(|site| site.key.clone()).collect();
    let mut fresh: HashMap<_, _> = fresh
        .into_iter()
        .map(|site| (site.key.clone(), site))
        .collect();
    let mut result = Vec::new();
    let mut known = HashSet::new();
    for cached in previous {
        if !known.insert(cached.key.clone()) {
            continue;
        }
        if let Some(site) = fresh.remove(&cached.key) {
            result.push(site);
            continue;
        }
        let Ok(base_url) = reqwest::Url::parse(base) else {
            continue;
        };
        let Ok(api) = base_url.join(&cached.api) else {
            continue;
        };
        if api.origin() != base_url.origin() || !api.path().starts_with("/spider/") {
            continue;
        }
        result.push(Site {
            key: cached.key.clone(),
            name: cached.name.clone(),
            api: api.to_string(),
            ext: rebase(&cached.ext, &cached.base, base),
            searchable: cached.searchable,
            retained: true,
        });
    }
    for key in order {
        if let Some(site) = fresh.remove(&key) {
            result.push(site);
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_updates_existing_appends_new_and_retains_missing_routes() {
        let site = |key: &str, name: &str, port: u16| Site {
            key: key.into(),
            name: name.into(),
            api: format!("http://127.0.0.1:{port}/spider/{key}/3"),
            searchable: true,
            ..Default::default()
        };
        let old = snapshot(
            &[site("a", "Old A", 1), site("b", "Old B", 1)],
            "http://127.0.0.1:1",
        );
        let merged = merge(
            &old,
            vec![site("a", "New A", 2), site("c", "New C", 2)],
            "http://127.0.0.1:2",
        );
        assert_eq!(
            merged
                .iter()
                .map(|site| site.key.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "b", "c"]
        );
        assert_eq!(merged[0].name, "New A");
        assert!(!merged[0].retained);
        assert!(merged[1].retained);
        assert_eq!(merged[1].api, "http://127.0.0.1:2/spider/b/3");
    }
}
