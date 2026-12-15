use super::*;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct CachedSite {
    key: String,
    name: String,
    api: String,
    base: String,
    ext: Value,
    searchable: bool,
    #[serde(default)] filterable: bool,
    #[serde(default)] parsing: Value,
    #[serde(default="enabled_default")] enabled:bool,
    #[serde(default)] kind:SiteKind,
}
fn enabled_default()->bool{true}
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
                api: if site.kind==SiteKind::Cms{site.api.clone()}else{path},
                base: base.into(),
                ext: site.ext.clone(),
                searchable: site.searchable,
                filterable: site.filterable,
                parsing: site.parsing.clone(),
                enabled:site.enabled,kind:site.kind,
            })
        })
        .collect()
}
pub(super) fn restore_cms(previous:&[CachedSite])->Vec<Site>{
    previous.iter().filter(|cached|cached.kind==SiteKind::Cms).filter_map(|cached|{
        let url=reqwest::Url::parse(&cached.api).ok()?;
        if !matches!(url.scheme(),"http"|"https"){return None;}
        Some(Site{key:cached.key.clone(),name:cached.name.clone(),api:cached.api.clone(),ext:cached.ext.clone(),parsing:cached.parsing.clone(),searchable:cached.searchable,filterable:cached.filterable,enabled:cached.enabled,kind:SiteKind::Cms,retained:true,..Default::default()})
    }).collect()
}
fn rebase(value: &Value, old: &str, new: &str) -> Value {
    rebase_from(value, &[old], new)
}
pub(super) fn rebase_from(value: &Value, origins: &[impl AsRef<str>], new: &str) -> Value {
    match value {
        Value::String(text) => {
            let (prefix, url) = text.strip_prefix("json:").map_or(("", text.as_str()), |url| ("json:", url));
            Value::String(origins.iter().find_map(|old| {
                let old = old.as_ref();
                url.strip_prefix(old)
                    .filter(|tail| !old.is_empty() && (tail.is_empty() || tail.starts_with(['/', '?', '#'])))
                    .map(|tail| format!("{prefix}{new}{tail}"))
            }).unwrap_or_else(|| text.clone()))
        }
        Value::Array(values) => {
            Value::Array(values.iter().map(|value| rebase_from(value, origins, new)).collect())
        }
        Value::Object(values) => Value::Object(
            values
                .iter()
                .map(|(key, value)| (key.clone(), rebase_from(value, origins, new)))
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
            parsing: rebase(&cached.parsing,&cached.base,base),
            searchable: cached.searchable,
            filterable: cached.filterable,
            retained: true,enabled:cached.enabled,
            ..Default::default()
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
    fn only_rebase_an_exact_local_origin_after_restart() {
        let old = "http://127.0.0.1:3210";
        let new = "http://127.0.0.1:7890";
        let value = json!({"urls":[format!("{old}/play"),format!("{old}1/other"),"https://example.invalid"]});
        let updated = rebase(&value,old,new);
        assert_eq!(updated["urls"][0],format!("{new}/play"));
        assert_eq!(updated["urls"][1],value["urls"][1]);
        assert_eq!(rebase(&value,"",new),value);
    }
    #[test]
    fn cms_snapshot_retains_remote_url_and_disabled_state_for_offline_metadata(){
        let site=Site{key:"one:cms".into(),name:"CMS".into(),api:"https://example.invalid/api.php/provide/vod/?token=abc".into(),kind:SiteKind::Cms,enabled:false,searchable:true,..Default::default()};
        let cached=snapshot(&[site.clone()],"");let restored=restore_cms(&cached);assert_eq!(restored.len(),1);assert_eq!(restored[0].api,site.api);assert!(!restored[0].enabled);assert!(restored[0].retained);
    }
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
