//! Tab-owned .utv projects with legacy .utvbox compatibility. Only CatPaw Node subscriptions are executed.
use crate::localization::tr;
use eframe::egui;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
mod aggregate;
mod catalog_cache;
mod duplicates;
mod episodes;
pub(crate) mod runtime;
mod posters;
mod subscriptions;
mod cms;
mod parser;
mod settings;
mod subscription_io;
pub(crate) use posters::Posters;
mod search;
pub(crate) use search::history_ui as search_history_ui;
pub(crate) use search::history_popup as search_history_popup;
mod stations;
pub(crate) use episodes::Player as EpisodePlayer;

#[derive(Clone, Default)]
pub(crate) struct Playback {
    pub url: String,
    pub title: String,
    pub headers: String,
    pub lease: Option<ServiceLease>,
    pub player: Option<Arc<std::sync::Mutex<EpisodePlayer>>>,
    pub key: Option<PathBuf>,
}
#[derive(Clone)]
pub(crate) struct ServiceLease {
    _inner: Arc<runtime::Service>,
}

fn activate_library_tab(ctx:&egui::Context,path:&Path,site:&str,movie:&str)->bool{
    let key=episodes::tab_key(path,&episodes::key(site,movie));
    let open=ctx.data(|data|data.get_temp::<Vec<PathBuf>>(egui::Id::new("tvbox_open_playback_tabs"))).unwrap_or_default();
    if !open.contains(&key){return false;}
    ctx.data_mut(|data|data.insert_temp(egui::Id::new("tvbox_activate_playback_tab"),key));true
}
pub fn is_project(path: &Path) -> bool {
    path.extension()
        .is_some_and(|v| v.eq_ignore_ascii_case("utv") || v.eq_ignore_ascii_case("utvbox"))
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: String,
    schema_version: u32,
    title: String,
    source: String,
    #[serde(default)] subscriptions:Vec<subscriptions::Subscription>,
    #[serde(default)] subscriptions_initialized:bool,
    #[serde(default)] site_enabled:HashMap<String,bool>,
    #[serde(default)]
    resolved: String,
    #[serde(default)]
    site: String,
    #[serde(default)]
    category: String,
    #[serde(default = "first_page")]
    page: u32,
    #[serde(default)]
    query: String,
    #[serde(default)]
    search: bool,
    #[serde(default)]
    search_history: Vec<String>,
    #[serde(default)] recommendation_source:String,
    #[serde(default="enabled_by_default")]
    auto_switch_lines:bool,
    #[serde(default="default_batch_threads")]
    batch_threads:usize,
    #[serde(default="enabled_by_default")]
    auto_refresh:bool,
    #[serde(default="default_refresh_hours")]
    refresh_hours:u32,
    #[serde(default,skip_serializing_if="HashMap::is_empty")]
    subscription_times:HashMap<String,u64>,
    #[serde(default)]
    last_browse: Option<BrowseState>,
    #[serde(default)]
    favorites: Vec<SavedMovie>,
    #[serde(default="history_section")]
    library_section:u8,
    #[serde(default)]
    history: Vec<SavedMovie>,
    #[serde(default)]
    episodes: HashMap<String, episodes::SharedPreferences>,
    #[serde(default)]
    site_cache: HashMap<String, Vec<stations::CachedSite>>,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            format: "UnityYAMLViewer.TVBox".into(),
            schema_version: 1,
            title: "TvBox".into(),
            source: String::new(),
            subscriptions:Vec::new(),subscriptions_initialized:true,site_enabled:HashMap::new(),
            resolved: String::new(),
            site: String::new(),
            category: String::new(),
            page: 1,
            query: String::new(),
            search: false,
            search_history: Vec::new(),
            recommendation_source:String::new(),
            auto_switch_lines:true,
            batch_threads:default_batch_threads(),
            auto_refresh:true,refresh_hours:default_refresh_hours(),subscription_times:HashMap::new(),
            last_browse: None,
            favorites: Vec::new(),
            library_section:2,
            history: Vec::new(),
            episodes: HashMap::new(),
            site_cache: HashMap::new(),
        }
    }
}
fn history_section()->u8{2}
fn enabled_by_default()->bool{true}
fn default_refresh_hours()->u32{24}
fn default_batch_threads()->usize{4}
fn first_page() -> u32 {
    1
}
#[derive(Clone, Serialize, Deserialize)]
struct SavedMovie {
    site: String,
    #[serde(default)]
    site_name: String,
    movie: Movie,
}
#[derive(Clone, Default, Serialize, Deserialize)]
struct Movie {
    #[serde(default, rename = "_utvbox_recommendation")]
    recommendation: bool,
    #[serde(default,rename="_utvbox_feed_site")] feed_site:String,
    #[serde(default, deserialize_with = "string_value")]
    vod_id: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_name: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_pic: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_remarks: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_content: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_play_from: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_play_url: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_year: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_area: String,
    #[serde(default, deserialize_with = "string_value")]
    type_name: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_actor: String,
    #[serde(default, deserialize_with = "string_value")]
    vod_director: String,
}
fn string_value<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = Value::deserialize(d)?;
    Ok(if value.is_null() {
        String::new()
    } else {
        value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string())
    })
}
#[derive(Clone,Copy,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum SiteKind {#[default] CatPaw,Cms}
#[derive(Clone, Default)]
struct Site {
    key: String,
    name: String,
    api: String,
    ext: Value,
    searchable: bool,
    filterable: bool,
    retained: bool,
    enabled:bool,
    subscription:String,
    source_url:String,
    lease:Option<ServiceLease>,
    kind:SiteKind,
    parsing: Value,
}
impl Site {
    fn initialize(&self,seconds:u64)->Result<(),String>{if self.kind==SiteKind::Cms{Ok(())}else{runtime::initialize(self,seconds)}}
    fn request(&self,route:&str,body:&Value,seconds:u64)->Result<Value,String>{if self.kind==SiteKind::Cms{cms::request(self,route,body,seconds)}else{runtime::request(self,route,body,seconds)}}
}
#[cfg(test)]
fn sites(config:&Value,base:&str)->Result<Vec<Site>,String>{parse_sites(config,base,false)}
fn parse_sites(config: &Value, base: &str,include_disabled:bool) -> Result<Vec<Site>, String> {
    let items = config
        .pointer("/video/sites")
        .and_then(Value::as_array)
        .ok_or("JS 服务未返回站点配置")?;
    let base = reqwest::Url::parse(base).map_err(|e| e.to_string())?;
    let mut output = Vec::new();
    for item in items.iter().take(2000) {
        if !include_disabled&&(item["enable"] == false || item["enable"] == 0) {
            continue;
        }
        let Some(api) = item["api"].as_str() else {
            continue;
        };
        let url = base.join(api).map_err(|e| e.to_string())?;
        // Only the service's own loopback routes use this adapter, never Android class names.
        if url.origin() != base.origin() || !url.path().starts_with("/spider/") {
            continue;
        }
        let key = item["key"].as_str().unwrap_or(api).to_owned();
        let name = item["name"].as_str().unwrap_or(&key).to_owned();
        output.push(Site {
            key,
            name,
            api: url.to_string(),
            ext: item.get("ext").cloned().unwrap_or(json!("")),
            searchable: item
                .get("searchable")
                .or_else(|| item.get("supportSearch"))
                .is_none_or(|value| {
                    value != false && value != 0 && value != "0" && value != "false"
                }),
            filterable: item.get("filterable").is_some_and(|value| {
                value == true || value == 1 || value == "1" || value == "true"
            }),
            retained: false,
            parsing: parser::configuration(config,item),
            enabled:item["enable"]!=false&&item["enable"]!=0,
            ..Default::default()
        });
    }
    if output.is_empty()&&!include_disabled {
        return Err("没有可用的 CatPaw 站点".into());
    }
    Ok(output)
}
fn movies(value: &Value) -> Result<Vec<Movie>, String> {
    let Some(list) = value.get("list").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    list.iter()
        .take(1000)
        .map(|item| serde_json::from_value(item.clone()).map_err(|e| e.to_string()))
        .collect()
}
fn read(path: &Path) -> Result<(Document, Vec<u8>), String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 8 * 1024 * 1024 {
        return Err("影视工程文件过大".into());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let doc: Document = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if doc.format != "UnityYAMLViewer.TVBox" || doc.schema_version != 1 {
        return Err("不支持的影视工程格式或版本".into());
    }
    Ok((doc, bytes))
}
fn save(path: &Path, doc: &Document, expected: Option<&[u8]>) -> Result<Vec<u8>, String> {
    if let Some(expected) = expected {
        if fs::read(path).map_err(|e| e.to_string())? != expected {
            return Err("工程已被其他程序修改，请重载后再操作".into());
        }
    }
    let bytes = serde_json::to_vec_pretty(doc).map_err(|e| e.to_string())?;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("影视工程文件过大".into());
    }
    let temporary = path.with_extension(format!(
        "utvbox-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut owns_temporary = false;
    let result: Result<(), String> = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|e| e.to_string())?;
        owns_temporary = true;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        if let Some(expected) = expected {
            if fs::read(path).map_err(|e| e.to_string())? != expected {
                return Err("工程已被其他程序修改，请重载后再操作".into());
            }
            crate::playlist::replace(&temporary, path)?;
        } else {
            // Initial creation is exclusive, including races after a save dialog.
            let mut created = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|e| e.to_string())?;
            if let Err(error) = created.write_all(&bytes).and_then(|_| created.sync_all()) {
                drop(created);
                let _ = fs::remove_file(path);
                return Err(error.to_string());
            }
        }
        Ok(())
    })();
    if owns_temporary {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    Ok(bytes)
}
pub fn create() -> Option<PathBuf> {
    let mut path = rfd::FileDialog::new()
        .set_file_name("TvBox.utv")
        .add_filter("UTV", &["utv"])
        .save_file()?;
    path.set_extension("utv");
    let doc = Document::default();
    match save(&path, &doc, None) {
        Ok(_) => Some(path),
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title(tr("创建失败"))
                .set_description(tr(&e))
                .set_level(rfd::MessageLevel::Error)
                .show();
            None
        }
    }
}

enum Event {
    Started(subscriptions::Loaded, BrowseState),
    InitialContent(Result<Value,String>, BrowseState, String),
    Content(Value, BrowseState),
    More(Value, BrowseState),
    Detail(String,Value),
}
#[derive(Clone, Default, Serialize, Deserialize)]
struct BrowseState {
    site: String,
    category: String,
    page: u32,
    query: String,
    search: bool,
    #[serde(default)]
    extend: HashMap<String, String>,
}
#[derive(Clone)]
struct FilterGroup {
    key: String,
    name: String,
    options: Vec<(String, String)>,
}
fn filter_groups(definitions: &Value, category: &str) -> Vec<FilterGroup> {
    let groups = definitions.get(category).or_else(|| definitions.get("list")).or_else(|| definitions.as_array().map(|_| definitions));
    let Some(groups) = groups.and_then(Value::as_array) else { return Vec::new() };
    groups.iter().filter_map(|group| {
        let key = group.get("key").or_else(|| group.get("id")).or_else(|| group.get("field"))?.as_str()?.to_owned();
        let name = group.get("name").or_else(|| group.get("label")).or_else(|| group.get("title")).and_then(Value::as_str).unwrap_or(&key).to_owned();
        let values = group.get("value").or_else(|| group.get("values")).or_else(|| group.get("options"))?.as_array()?;
        let options: Vec<_> = values.iter().filter_map(|option| {
            let label = option.get("n").or_else(|| option.get("name")).or_else(|| option.get("label")).and_then(Value::as_str).or_else(|| option.as_str())?.to_owned();
            let value = option.get("v").or_else(|| option.get("value")).or_else(|| option.get("id")).or_else(|| option.as_str().map(|_| option))?;
            let value = value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string());
            (!value.is_empty()).then_some((label, value))
        }).collect();
        (!options.is_empty()).then_some(FilterGroup { key, name, options })
    }).collect()
}
fn show_filter_icon(groups: &[FilterGroup]) -> bool {
    !groups.is_empty()
}
fn filter_metadata(value: &Value, category: &str) -> Option<Value> {
    let decode = |raw: &Value| match raw {
        Value::String(text) => serde_json::from_str::<Value>(text).unwrap_or(Value::Null),
        value => value.clone(),
    };
    let mut by_category = serde_json::Map::new();
    for class in value["class"].as_array().into_iter().flatten() {
        let Some(id) = class["type_id"].as_str().map(str::to_owned)
            .or_else(|| class["type_id"].as_i64().map(|id| id.to_string())) else { continue };
        let mut groups = Vec::new();
        // Preserve explicit type_extend fields; converUrl is an additional
        // source for app-style sites, not a replacement for standard metadata.
        let mut extend = decode(&class["converUrl"]).as_object().cloned().unwrap_or_default();
        if let Some(explicit) = decode(&class["type_extend"]).as_object() {
            extend.extend(explicit.clone());
        }
        for (key, name) in [("class", "类型"), ("area", "地区"), ("lang", "语言"), ("year", "年份"), ("extend_sort", "排序")] {
            let Some(raw_values) = extend.get(key) else { continue };
            let values = match raw_values {
                Value::String(text) => text.split(',').map(str::trim).filter(|v| !v.is_empty())
                    .map(|v| json!({"n":v,"v":v})).collect::<Vec<_>>(),
                Value::Array(values) => values.clone(),
                _ => Vec::new(),
            };
            if !values.is_empty() {
                groups.push(json!({"key":key,"name":name,"value":values}));
            }
        }
        if !groups.is_empty() {
            by_category.insert(id.clone(), Value::Array(groups));
        }
        for field in ["filter", "filters"] {
            let mut metadata = Value::Object(by_category);
            merge_filter_metadata(&mut metadata, decode(&class[field]), &id);
            by_category = metadata.as_object().cloned().unwrap_or_default();
        }
    }
    let mut metadata = Value::Object(by_category);
    // Standard definitions win for their categories. Empty definitions must
    // not hide usable class-level fallbacks or definitions for other classes.
    for field in ["filter", "filters"] {
        merge_filter_metadata(&mut metadata, decode(&value[field]), category);
    }
    match &metadata {
        Value::Object(values) if values.is_empty() => None,
        Value::Null => None,
        _ => Some(metadata),
    }
}
fn merged_filter_metadata(primary: &Value, secondary: &Value, category: &str) -> Value {
    let mut merged = Value::Null;
    for value in [primary, secondary] {
        if let Some(filters) = filter_metadata(value, category) {
            merge_filter_metadata(&mut merged, filters, category);
        }
    }
    merged
}
fn merge_filter_metadata(current: &mut Value, incoming: Value, category: &str) {
    let non_empty = |value: &Value| match value {
        Value::Array(values) => !values.is_empty(),
        Value::Object(values) => !values.is_empty(),
        _ => false,
    };
    if !non_empty(&incoming) {
        return;
    }
    if let Some(groups) = incoming.as_array() {
        if filter_groups(&incoming, "").is_empty() { return; }
        if category.is_empty() {
            *current = incoming;
        } else {
            if !current.is_object() {
                *current = json!({});
            }
            current.as_object_mut().unwrap().insert(category.to_owned(), json!(groups));
        }
        return;
    }
    if let Some(object) = incoming.as_object() {
        if let Some(groups) = object.get("list").filter(|groups|groups.is_array()) {
            merge_filter_metadata(current, groups.clone(), category);
            return;
        }
        let is_group = object.contains_key("key") || object.contains_key("field")
            || (object.contains_key("id") && ["value", "values", "options"].iter().any(|key|object.contains_key(*key)));
        if is_group {
            merge_filter_metadata(current, json!([incoming]), category);
            return;
        }
        if !current.is_object() {
            *current = json!({});
        }
        let target = current.as_object_mut().unwrap();
        for (key, value) in object {
            if non_empty(value) && !filter_groups(value, "").is_empty() {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}
fn same_catalog(a: &BrowseState, b: &BrowseState) -> bool {
    a.site == b.site
        && a.category == b.category
        && a.search == b.search
        && a.extend == b.extend
        && (!a.search || a.query == b.query)
}
fn movie_key(movie: &Movie) -> String {
    if movie.vod_id.is_empty() {
        movie.vod_name.clone()
    } else {
        movie.vod_id.clone()
    }
}
fn terminal_catalog_page(value:&Value,page:u32)->bool{
    value["list"].as_array().is_some_and(Vec::is_empty)
        ||value["pagecount"].as_u64().or_else(||value["pagecount"].as_str()?.parse().ok()).is_some_and(|pages|pages<=page as u64)
}
fn repeated_catalog_page(repeats:&mut HashMap<Vec<String>,u8>,items:&[Movie],has_new:bool,terminal:bool)->bool{
    if has_new||terminal {repeats.clear();return false;}
    let count=repeats.entry(items.iter().map(movie_key).collect()).or_default();
    *count=count.saturating_add(1);
    *count>=3
}
fn recommendation_site(site: &Site) -> bool {
    reqwest::Url::parse(&site.api).is_ok_and(|url| url.path().starts_with("/spider/douban/"))
}
fn recommendation_source(sites:&[Site],current:&str,preference:&str)->Option<Site>{
    let current_site=||sites.iter().find(|site|site.key==current).cloned();
    if preference=="@current"{return current_site();}
    if !preference.is_empty(){return sites.iter().find(|site|site.key==preference).cloned().or_else(current_site);}
    sites.iter().find(|site|!site.retained&&recommendation_site(site)).cloned().or_else(current_site)
}
fn homepage(
    site: &Site,
    sites: &[Site],
    state: &BrowseState,
    initialize: bool,
    preference:&str,
) -> Result<Value, String> {
    let deadline=std::time::Instant::now()+std::time::Duration::from_secs(60);
    homepage_with(site,sites,preference,|source,first|fetch_content_until(source,state,true,first,deadline),initialize)
}
fn clean_home_list(value:&mut Value){
    if let Some(list)=value["list"].as_array_mut(){list.retain(|movie|movie["vod_id"]!="config-center"&&movie["vod_name"]!="扫码配置");}
}
fn home_has_movies(value:&Value)->bool{value["list"].as_array().is_some_and(|list|!list.is_empty())}
fn homepage_with(site:&Site,sites:&[Site],preference:&str,mut fetch:impl FnMut(&Site,bool)->Result<Value,String>,initialize:bool)->Result<Value,String>{
    let original=fetch(site,initialize);let original_error=original.as_ref().err().cloned();
    let mut value=original.unwrap_or_else(|_|json!({"class":[],"list":[]}));clean_home_list(&mut value);
    let mut tried=HashSet::from([site.key.clone()]);
    if let Some(source)=recommendation_source(sites,&site.key,preference){
        if tried.insert(source.key.clone()) {if let Ok(mut feed)=fetch(&source,true){
            clean_home_list(&mut feed);if home_has_movies(&feed){merge_home_feed(&mut value,feed,&source.key);}
        }}
    }
    // Follow-site is a preference, not a request to leave an empty home blank.
    if preference=="@current"&&!home_has_movies(&value){
        if let Some(source)=recommendation_source(sites,&site.key,""){
            if tried.insert(source.key.clone()){if let Ok(mut feed)=fetch(&source,true){
                clean_home_list(&mut feed);if home_has_movies(&feed){merge_home_feed(&mut value,feed,&source.key);}
            }}
        }
    }
    if !home_has_movies(&value){if let Some(error)=original_error{return Err(error);}}
    value["pagecount"]=json!(1);Ok(value)
}
fn merge_home_feed(value:&mut Value,feed:Value,site:&str){
    value["list"]=feed["list"].clone();
    if let Some(list)=value["list"].as_array_mut(){for movie in list{movie["_utvbox_feed_site"]=json!(site);}}
}

fn fetch_content(
    site: &Site,
    state: &BrowseState,
    home: bool,
    initialize: bool,
) -> Result<Value, String> {
    fetch_content_until(
        site,
        state,
        home,
        initialize,
        std::time::Instant::now() + std::time::Duration::from_secs(14),
    )
}
fn fetch_content_until(
    site: &Site,
    state: &BrowseState,
    home: bool,
    initialize: bool,
    deadline: std::time::Instant,
) -> Result<Value, String> {
    let remaining = || -> Result<u64, String> {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err(tr("加载超时，请重试或更换站点").into());
        }
        Ok((left.as_secs_f64().ceil() as u64).min(25))
    };
    if initialize {
        site.initialize(remaining()?)?;
    }
    let (route, body) = if home {
        ("home", json!({"filter":true}))
    } else if state.search {
        (
            "search",
            json!({"wd":state.query,"key":state.query,"page":state.page.to_string(),"pg":state.page.to_string(),"quick":false}),
        )
    } else {
        (
            "category",
            json!({"id":state.category,"tid":state.category,"page":state.page.to_string(),"pg":state.page.to_string(),"filter":true,"filters":state.extend,"extend":state.extend}),
        )
    };
    let mut value = site.request(route, &body, remaining()?)?;
    if home {
        if value["class"].as_array().is_none() {
            value["class"] = json!([]);
        }
        if value["list"].as_array().is_none_or(|v| v.is_empty()) {
            if let Ok(videos) = remaining().and_then(|seconds| {
                site.request("homeVideo", &json!({}), seconds)
            }) {
                value["list"] = videos["list"].clone();
            }
        }
    }
    if !home && !value["list"].is_array() {
        return Err("影视接口未返回影片列表".into());
    }
    if recommendation_site(site) {
        if let Some(list) = value["list"].as_array_mut() {
            for movie in list {
                if let Some(movie) = movie.as_object_mut() {
                    movie.insert("_utvbox_recommendation".into(), Value::Bool(true));
                }
            }
        }
    }
    movies(&value)?;
    Ok(value)
}
fn site_match(name: &str, query: &str) -> Option<usize> {
    let normalize = |value: &str| {
        value
            .to_lowercase()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    let name = normalize(name);
    let query = normalize(query);
    if query.is_empty() {
        return Some(0);
    }
    if let Some(offset) = name.find(&query) {
        return Some(offset);
    }
    let mut chars = name.chars();
    let mut skipped = 0;
    for wanted in query.chars() {
        loop {
            match chars.next() {
                Some(c) if c == wanted => break,
                Some(_) => skipped += 1,
                None => return None,
            }
        }
    }
    Some(10000 + skipped)
}
fn apply_favorite(doc: &mut Document, change: Option<&(SavedMovie, bool)>) {
    let Some((movie, favorite)) = change else {
        return;
    };
    doc.favorites
        .retain(|entry| entry.site != movie.site || entry.movie.vod_id != movie.movie.vod_id);
    if *favorite {
        doc.favorites.insert(0, movie.clone());
        doc.favorites.truncate(1000);
    }
}
pub(crate) enum DetailAction {Play,Favorite(bool),Search}
pub(crate) fn detail_action(ui:&mut egui::Ui,label:&str,action:DetailAction)->egui::Response{
    let primary=matches!(action,DetailAction::Play);
    let font=egui::TextStyle::Button.resolve(ui.style());
    let text=ui.painter().layout_no_wrap(label.to_owned(),font,egui::Color32::WHITE);
    let response=ui.add(egui::Button::new("").min_size(egui::vec2(text.size().x+44.0,32.0))
        .corner_radius(5).fill(if primary{crate::theme::BLUE}else if matches!(action,DetailAction::Favorite(true)){egui::Color32::from_rgb(35,145,75)}else{egui::Color32::from_white_alpha(25)})
        .stroke(egui::Stroke::NONE));
    let icon=egui::Rect::from_center_size(egui::pos2(response.rect.left()+18.0,response.rect.center().y),egui::vec2(16.0,16.0));
    let color=egui::Color32::WHITE;
    match action {
        DetailAction::Play=>crate::icons::paint(ui,crate::icons::Icon::Play,icon,color),
        DetailAction::Search=>crate::icons::paint(ui,crate::icons::Icon::Search,icon,color),
        DetailAction::Favorite(filled)=>crate::icons::paint_star(ui,icon,color,filled),
    }
    ui.painter().galley(egui::pos2(response.rect.left()+32.0,response.rect.center().y-text.mesh_bounds.center().y),text,color);
    response
}
pub(crate) fn description_ui(ui:&mut egui::Ui,text:&str,expanded:&mut bool){
    description_with_toggle(ui, text, expanded, egui::RichText::new);
}
pub(crate) fn description_with_toggle(ui:&mut egui::Ui,text:&str,expanded:&mut bool,style:impl FnOnce(&'static str)->egui::RichText){
    if text.trim().is_empty(){return;}
    let font=egui::TextStyle::Body.resolve(ui.style());let color=ui.visuals().text_color();
    let label=tr(if *expanded{"收起"}else{"展开"});
    let button_width=ui.painter().layout_no_wrap(label.to_owned(),egui::TextStyle::Button.resolve(ui.style()),color).size().x+ui.spacing().button_padding.x*2.0;
    let gap=ui.spacing().item_spacing.x;let width=(ui.available_width()-button_width-gap).max(1.0);
    let mut job=egui::text::LayoutJob::simple(text.to_owned(),font,color,width);job.wrap.max_rows=3;
    let collapsed=ui.painter().layout_job(job.clone());
    if !collapsed.elided{ui.label(text);return;}
    let galley=if *expanded{job.wrap.max_rows=usize::MAX;ui.painter().layout_job(job)}else{collapsed};
    let height=(galley.size().y+4.0).max(ui.spacing().interact_size.y);
    let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),height),egui::Sense::hover());
    if let Some(row)=galley.rows.last(){
        let center=rect.min+egui::vec2(row.rect().right()+gap+button_width/2.0,row.rect().center().y+2.0);
        let button=egui::Rect::from_center_size(center,egui::vec2(button_width,ui.spacing().interact_size.y));
        if ui.put(button,egui::Button::new(style(label)).frame(false)).clicked(){*expanded=!*expanded;}
    }
    ui.painter().galley(rect.min+egui::vec2(0.0,2.0),galley,color);
}
fn poster_uv(image: egui::Vec2, bounds: egui::Vec2) -> egui::Rect {
    let scale = (bounds.x / image.x.max(1.0)).max(bounds.y / image.y.max(1.0));
    let fraction = bounds / (image * scale);
    egui::Rect::from_center_size(egui::pos2(0.5, 0.5), fraction)
}

fn poster_placeholder(ui: &egui::Ui, bounds: egui::Rect) {
    let painter = ui
        .painter()
        .with_clip_rect(bounds.intersect(ui.clip_rect()));
    let color = ui.visuals().text_color().gamma_multiply(0.28);
    let unit = bounds.width().min(bounds.height()) * 0.56;
    let center = bounds.center() - egui::vec2(0.0, bounds.height() * 0.06);
    let screen = egui::Rect::from_center_size(center, egui::vec2(unit, unit * 0.66));
    let stroke = egui::Stroke::new((unit * 0.055).max(2.0), color);
    painter.rect_stroke(screen, unit * 0.08, stroke, egui::StrokeKind::Inside);
    let antenna = egui::pos2(center.x, screen.top());
    painter.line_segment(
        [antenna, antenna + egui::vec2(-unit * 0.22, -unit * 0.20)],
        stroke,
    );
    painter.line_segment(
        [antenna, antenna + egui::vec2(unit * 0.22, -unit * 0.20)],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - unit * 0.24, screen.bottom() + unit * 0.12),
            egui::pos2(center.x + unit * 0.24, screen.bottom() + unit * 0.12),
        ],
        stroke,
    );
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + egui::vec2(-unit * 0.10, -unit * 0.15),
            center + egui::vec2(-unit * 0.10, unit * 0.15),
            center + egui::vec2(unit * 0.17, 0.0),
        ],
        color,
        egui::Stroke::NONE,
    ));
}

struct Pending {
    rx: mpsc::Receiver<Result<Event, String>>,
    cancel: Arc<AtomicBool>,
    deadline: Option<std::time::Instant>,
    kind: &'static str,
    started: std::time::Instant,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
#[derive(Default)]
pub struct Projects {
    open: HashMap<PathBuf, Result<Project, String>>,
    shared: HashMap<(PathBuf, String), std::sync::Weak<std::sync::Mutex<episodes::Preferences>>>,
}
impl Projects {
    pub fn sync_episode_settings(&mut self, ctx: &egui::Context) {
        for change in episodes::take_changes(ctx) {
            self.shared.insert(
                (change.project.clone(), change.key.clone()),
                Arc::downgrade(&change.preferences),
            );
            let result = if let Some(Ok(project)) = self.open.get_mut(&change.project) {
                project
                    .doc
                    .episodes
                    .insert(change.key.clone(), change.preferences.clone());
                if let Some(played) = &change.played {
                    record_history(&mut project.doc, played);
                }
                apply_favorite(&mut project.doc, change.favorite.as_ref());
                match save(&change.project, &project.doc, Some(&project.disk)) {
                    Ok(bytes) => {
                        project.disk = bytes;
                        Ok(())
                    }
                    Err(error) => {
                        project.error = error.clone();
                        Err(error)
                    }
                }
            } else {
                read(&change.project).and_then(|(mut doc, disk)| {
                    doc.episodes.insert(change.key, change.preferences.clone());
                    if let Some(played) = &change.played {
                        record_history(&mut doc, played);
                    }
                    apply_favorite(&mut doc, change.favorite.as_ref());
                    save(&change.project, &doc, Some(&disk)).map(|_| ())
                })
            };
            change
                .preferences
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .save_error = result.err().unwrap_or_default();
        }
    }
    pub fn forget(&mut self, path: &Path) {
        self.open.remove(path);
    }
    pub fn show(&mut self, ui: &mut egui::Ui, path: &Path) {
        if !self.open.contains_key(path) {
            let mut loaded = Project::load(path);
            if let Ok(project) = &mut loaded {
                self.shared.retain(|_, entry| entry.strong_count() > 0);
                for (key, preferences) in &mut project.doc.episodes {
                    let lookup = (path.to_owned(), key.clone());
                    if let Some(active) =
                        self.shared.get(&lookup).and_then(std::sync::Weak::upgrade)
                    {
                        *preferences = active;
                    } else {
                        self.shared.insert(lookup, Arc::downgrade(preferences));
                    }
                }
            }
            self.open.insert(path.to_owned(), loaded);
        }
        let entry = self.open.get_mut(path).unwrap();
        match entry {
            Ok(project) => project.show(ui, path),
            Err(e) => {
                ui.colored_label(ui.visuals().error_fg_color, e.as_str());
            }
        }
    }
}
struct Project {
    duplicates: duplicates::State,
    doc: Document,
    disk: Vec<u8>,
    service: Option<ServiceLease>,
    sites: Vec<Site>,
    pending: Option<Pending>,
    progress: Option<mpsc::Receiver<String>>,
    phase_started: Option<std::time::Instant>,
    started: bool,
    editing: bool,
    title_editing: bool,
    title_focus: bool,
    title_input: String,
    services:HashMap<String,ServiceLease>,
    all_sites:Vec<Site>,
    subscription_status:HashMap<String,String>,
    settings_reload:Option<std::time::Instant>,
    refresh_attempts:HashMap<String,u64>,
    settings_filter:String,
    recommendation_reload:bool,
    node: Option<PathBuf>,
    page: u32,
    pages: u32,
    catalog_end_confirmed: bool,
    category: String,
    classes: Vec<(String, String)>,
    filter_definitions: Value,
    filter_panel_open: bool,
    extend: HashMap<String, String>,
    list: Vec<Movie>,
    detail_tab:Option<(String,Movie)>,
    description_expanded:bool,
    library_resume: Option<(String,String)>,
    query: String,
    search_input:String,
    search: bool,
    section: u8,
    library_section:u8,
    browse_return: Option<BrowseState>,
    search_return: Option<BrowseState>,
    error: String,
    notice: String,
    initialized: HashSet<String>,
    posters: Posters,
    shown: BrowseState,
    status_error: String,
    site_filter: String,
    detail_line: usize,
    detail_range: usize,
    more: Option<Pending>,
    more_blocked: bool,
    repeated_pages: HashMap<Vec<String>,u8>,
    catalog_revision: u64,
    catalog_cache: catalog_cache::Store,
    catalog_pages: std::collections::BTreeMap<u32, Vec<Movie>>,
    catalog_scroll: f32,
    restore_scroll: Option<f32>,
    navigation_return: Option<catalog_cache::Snapshot>,
    refreshing_cache: bool,
    project_path: PathBuf,
    suggestions: search::Suggestions,
    aggregate: aggregate::Aggregate,
}
impl Project {
    fn load(path: &Path) -> Result<Self, String> {
        let (mut doc, disk) = read(path)?;
        subscriptions::migrate(&mut doc);
        // Browsing is transient; reopening a project always starts at home.
        doc.category.clear();
        doc.page = 1;
        doc.query.clear();
        doc.search = false;
        doc.last_browse = None;
        let library_section=if doc.library_section==1{1}else{2};
        doc.library_section=library_section;
        let category = String::new();
        let page = 1;
        let query = String::new();
        let search = false;
        let shown = BrowseState {
            site: doc.site.clone(),
            category: category.clone(),
            page,
            query: query.clone(),
            search,
            extend: HashMap::new(),
        };
        Ok(Self {
            doc,
            disk,
            service: None,
            sites: Vec::new(),
            pending: None,
            progress: None,
            phase_started: None,
            started: false,
            editing: false,
            title_editing: false,
            title_focus: false,
            title_input: String::new(),
            refresh_attempts:HashMap::new(),
            services:HashMap::new(),all_sites:Vec::new(),subscription_status:HashMap::new(),settings_reload:None,settings_filter:String::new(),recommendation_reload:false,
            duplicates: Default::default(),
            node: runtime::node_path(),
            page,
            pages: 1,
            catalog_end_confirmed: false,
            category,
            classes: Vec::new(),
            filter_definitions: Value::Null,
            filter_panel_open: false,
            extend: HashMap::new(),
            list: Vec::new(),
            detail_tab:None,description_expanded:false,
            library_resume: None,
            search_input:String::new(),
            query,
            search,
            section: 0,
            library_section,
            browse_return: None,
            search_return: None,
            error: String::new(),
            notice: String::new(),
            initialized: HashSet::new(),
            posters: Posters::default(),
            shown,
            status_error: String::new(),
            site_filter: String::new(),
            detail_line: 0,
            detail_range: 0,
            more: None,
            more_blocked: false,
            repeated_pages: Default::default(),
            catalog_revision: 0,
            catalog_cache: catalog_cache::Store::new(path),
            catalog_pages: Default::default(),
            catalog_scroll: 0.0,
            restore_scroll: None,
            navigation_return: None,
            refreshing_cache: false,
            project_path: path.to_owned(),
            suggestions: search::Suggestions::default(),
            aggregate: aggregate::Aggregate::default(),
        })
    }
    fn catalog_snapshot(&self) -> Option<catalog_cache::Snapshot> {
        if self.shown.site.is_empty() || self.shown.search {
            return None;
        }
        let mut chunks = self.catalog_pages.clone();
        if chunks.is_empty() {
            if self.list.is_empty() {
                return None;
            }
            chunks.insert(self.shown.page, self.list.clone());
        }
        let source_site=self.sites.iter().find(|site|site.key==self.shown.site);
        Some(catalog_cache::Snapshot {
            source:source_site.map(|site|site.source_url.clone()).filter(|source|!source.is_empty()).unwrap_or_else(||self.doc.source.clone()),
            base:source_site.and_then(|site|site.lease.clone()).or_else(||self.service.clone()).map(|service|service._inner.base()).unwrap_or_default(),
            state: self.shown.clone(),
            classes: self.classes.clone(),
            filter_definitions: self.filter_definitions.clone(),
            total_pages: self.pages,
            end_confirmed: self.catalog_end_confirmed,
            chunks,
            scroll: self.catalog_scroll,
        })
    }
    fn remember_catalog(&mut self) {
        if let Some(snapshot) = self.catalog_snapshot() {
            self.catalog_cache.put(snapshot);
        }
    }
    fn restore_catalog(&mut self, mut snapshot: catalog_cache::Snapshot) {
        self.duplicates.invalidate(true);
        self.repeated_pages.clear();
        if let Some(service)=self.sites.iter().find(|site|site.key==snapshot.state.site).and_then(|site|site.lease.as_ref()).or(self.service.as_ref()){
            snapshot.rebase(&service._inner.base());
        }
        self.apply_state(&snapshot.state);
        self.filter_definitions = snapshot.filter_definitions.clone();
        let groups=filter_groups(&self.filter_definitions,&self.category);
        self.extend.retain(|key,value|groups.iter().any(|group|group.key==*key&&group.options.iter().any(|(_,option)|option==value)));
        if groups.is_empty(){self.filter_panel_open=false;}
        self.shown = snapshot.state.clone();
        self.list = snapshot.list();
        self.classes = snapshot.classes;
        self.pages = snapshot.total_pages;
        self.catalog_end_confirmed = snapshot.end_confirmed;
        self.catalog_pages = snapshot.chunks;
        self.catalog_scroll = snapshot.scroll;
        self.restore_scroll = Some(snapshot.scroll);

        self.more = None;
        self.more_blocked = false;
        self.doc.category = self.category.clone();
        self.doc.page = self.page;
        self.doc.search = self.search;
        self.doc.query = self.query.clone();
    }
    fn stop_loading(&mut self) {
        self.pending = None;
        self.more = None;
        self.progress = None;
        self.phase_started = None;
        self.refreshing_cache = false;
        if let Some(previous) = self.navigation_return.take() {
            self.restore_catalog(previous);
        } else if self.shown.site == self.doc.site || self.sites.iter().any(|s|s.key == self.shown.site) {
            self.apply_state(&self.shown.clone());
        }
        self.notice = "已停止加载".into();
        self.status_error.clear();
        let path = self.project_path.clone();
        self.persist(&path);
    }
    fn remove_library_entry(&mut self,path:&Path,site:&str,id:&str,favorite:bool)->bool {
        let mut updated=self.doc.clone();
        let entries=if favorite{&mut updated.favorites}else{&mut updated.history};
        entries.retain(|entry|!(entry.site==site && entry.movie.vod_id==id));
        match save(path,&updated,Some(&self.disk)) {
            Ok(bytes)=>{
                self.doc=updated;self.disk=bytes;
                if favorite {if let Some(preferences)=self.doc.episodes.get(&episodes::key(site,id)){preferences.lock().unwrap_or_else(|e|e.into_inner()).favorite=false;}}
                true
            }
            Err(error)=>{crate::error_log::error("tvbox/library/delete",&error);self.error=error;false}
        }
    }
    fn persist(&mut self, path: &Path) {
        match save(path, &self.doc, Some(&self.disk)) {
            Ok(bytes) => self.disk = bytes,
            Err(e) => self.error = e,
        }
    }
    fn job(
        &mut self,
        ctx: &egui::Context,
        kind: &'static str,
        work: impl FnOnce(Arc<AtomicBool>) -> Result<Event, String> + Send + 'static,
    ) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.error.clear();
        self.refreshing_cache = false;
        self.navigation_return = None;
        self.notice = kind.into();
        self.status_error.clear();
        self.progress = None;
        self.phase_started = Some(std::time::Instant::now());
        let cancel = Arc::new(AtomicBool::new(false));
        self.pending = Some(Pending {
            rx,
            cancel: cancel.clone(),
            deadline: None,
            kind,
            started: std::time::Instant::now(),
        });
        std::thread::spawn(move || {
            let _ = tx.send(work(cancel));
            ctx.request_repaint();
        });
    }
    fn start(&mut self, ctx: &egui::Context, path: &Path) {
        self.load_subscriptions(ctx,path,None,true);
    }
    fn state(&self) -> BrowseState {
        BrowseState {
            site: self.doc.site.clone(),
            category: self.category.clone(),
            page: self.page,
            query: self.query.clone(),
            search: self.search,
            extend: self.extend.clone(),
        }
    }
    fn apply_state(&mut self, state: &BrowseState) {
        if self.shown.site != state.site {
            self.classes.clear();
            self.filter_definitions = Value::Null;
            self.filter_panel_open = false;
        }
        self.doc.site = state.site.clone();
        self.category = state.category.clone();
        self.page = state.page;
        self.query = state.query.clone();
        self.search = state.search;
        self.extend = state.extend.clone();
    }
    fn start_subscriptions(&mut self,ctx:&egui::Context,path:&Path,refresh:Option<String>){
        let now=subscriptions::now();
        for source in &self.doc.subscriptions {
            if source.enabled && refresh.as_ref().is_none_or(|id| id==&source.id) {
                self.refresh_attempts.insert(source.id.clone(),now);
            }
        }
        self.load_subscriptions(ctx, path, refresh, false);
    }
    fn load_subscriptions(&mut self,ctx:&egui::Context,path:&Path,refresh:Option<String>,cache_first:bool){
        self.settings_reload=None;
        if !self.doc.subscriptions.iter().any(|source|source.enabled&&!source.source.is_empty()){
            self.pending=None;self.more=None;self.aggregate.close();self.sites.clear();self.all_sites.clear();self.services.clear();self.service=None;self.list.clear();self.status_error.clear();self.error.clear();
            if self.doc.subscriptions.is_empty(){self.editing=true;self.section=3;}return;
        }
        let needs_node=self.doc.subscriptions.iter().any(|source|source.enabled&&source.kind!="cms"
            && !source.source.is_empty() && refresh.as_ref().is_none_or(|id| id == &source.id));
        if needs_node&&self.node.is_none(){self.editing=true;self.section=3;self.error=tr("请先下载或选择 Node.js 组件").into();return;}
        let node=self.node.clone().unwrap_or_default();
        self.remember_catalog();
        self.more = None;
        self.posters.retry_failed();
        let refresh = refresh.map(|id| subscriptions::Refresh {
            id, all: self.all_sites.clone(), status: self.subscription_status.clone(),
        });
        let doc=self.doc.clone();let existing=self.services.clone();let path=path.to_owned();let mut state=self.state();
        let (progress,phases)=mpsc::channel();
        let count=if refresh.is_some(){1}else{doc.subscriptions.iter().filter(|source|source.enabled).count()};
        self.job(ctx,if cache_first{"正在恢复订阅缓存…"}else{"正在检查订阅更新…"},move|cancel|{
            runtime::http_pool::reset();
            let report=|stage:&str|{let _=progress.send(stage.to_owned());};
            let started = std::time::Instant::now();
            let result=subscriptions::load(&doc,&existing,refresh.as_ref(),cache_first,&path,&node,&cancel,&report);
            if !cancel.load(Ordering::Relaxed) && (refresh.is_some() || !result.as_ref().is_ok_and(|loaded| loaded.warnings.is_empty())) {
                let outcome = match &result {
                    Err(_) => "failed",
                    Ok(loaded) if !loaded.warnings.is_empty() => "warning",
                    Ok(_) => "loaded",
                };
                runtime::diagnostics::diagnostic(format!("stage=subscriptions targeted={} cache_first={cache_first} outcome={outcome} elapsed_ms={}",refresh.is_some(),started.elapsed().as_millis()));
            }
            let loaded = result?;
            if !loaded.sites.is_empty(){
                let selected=loaded.sites.iter().position(|site|site.key==state.site).unwrap_or(0);
                let site=&loaded.sites[selected];
                if state.site!=site.key{state.site=site.key.clone();state.category.clear();state.extend.clear();state.page=1;state.search=false;}
            }else{state.site.clear();state.category.clear();state.page=1;state.search=false;}
            Ok(Event::Started(loaded,state))
        });
        // Per batch: online start (45s), verified cache (15s), /config (10s),
        // plus process overhead. Homepage and category have separate budgets.
        if let Some(pending)=&mut self.pending{pending.deadline=Some(std::time::Instant::now()+std::time::Duration::from_secs((count.div_ceil(3).max(1)*75) as u64));}
        self.progress=Some(phases);
    }

    fn accept_subscriptions(&mut self, ctx: &egui::Context, path: &Path, loaded: subscriptions::Loaded, state: BrowseState) {
        self.aggregate.close();
        self.suggestions.reset();
        self.duplicates.invalidate(true);
        self.doc.site_cache.extend(loaded.snapshots);
        self.doc.subscription_times.extend(loaded.times);
        subscriptions::prune_times(&mut self.doc);
        self.services = loaded.services;
        self.all_sites = loaded.all;
        self.sites = loaded.sites;
        self.subscription_status = loaded.status;
        self.initialized.clear();
        self.apply_state(&state);
        let selected = self.selected();
        self.service = selected.as_ref().and_then(|site| site.lease.clone()).or_else(|| self.services.values().next().cloned());
        if let Some(service) = &self.service { self.doc.resolved = service._inner.resolved.clone(); }
        if self.browse_return.as_ref().is_some_and(|previous|!self.sites.iter().any(|site|site.key==previous.site)){
            self.browse_return = Some(state.clone());
        }
        let warnings = loaded.warnings.join("\n");
        self.persist(path);
        let Some(site) = selected else {
            self.subscription_notice(warnings);
            self.list.clear();
            self.catalog_pages.clear();
            self.classes.clear();
            return;
        };
        if state.search && !state.query.is_empty() {
            self.subscription_notice(warnings);
            self.aggregate.start(ctx, state.query, &self.sites, &self.doc.site, self.service.clone());
            return;
        }
        // Commit the service before doing any upstream I/O. Stopping a slow
        // homepage, switching tabs or failing a category cannot roll it back.
        let sites = self.sites.clone();
        let preference = self.doc.recommendation_source.clone();
        self.job(ctx, "正在加载站点内容…", move |cancel| {
            let value = homepage(&site, &sites, &state, true, &preference).and_then(|home| {
                if state.category.is_empty() || state.search { return Ok(home); }
                if cancel.load(Ordering::Relaxed) { return Err("Cancelled".into()); }
                fetch_content(&site, &state, false, false).map(|mut page| {
                    page["class"] = home["class"].clone();
                    page["filters"] = merged_filter_metadata(&page, &home, &state.category);
                    page
                })
            });
            Ok(Event::InitialContent(value, state, warnings))
        });
    }

    fn subscription_notice(&mut self, warnings: String) {
        self.status_error = warnings;
        self.notice = if self.status_error.is_empty() { "订阅已加载" } else { "部分订阅更新失败" }.into();
    }
    fn selected(&self) -> Option<Site> {
        self.sites.iter().find(|s| s.key == self.doc.site).cloned()
    }
    fn content(&mut self, ctx: &egui::Context, home: bool) {
        if home{self.recommendation_reload=false;}
        self.more = None;
        let Some(site) = self.selected() else {
            return;
        };
        let mut state = self.state();
        let previous = self.catalog_snapshot();
        self.remember_catalog();
        let cached = self.catalog_cache.get(if site.source_url.is_empty(){&self.doc.source}else{&site.source_url}, &state);
        let hit = cached.is_some();
        if let Some(snapshot) = cached {
            state.page = snapshot.chunks.keys().next().copied().unwrap_or(1);
            self.restore_catalog(snapshot);
        } else {
            self.apply_state(&self.shown.clone());
            self.query = state.query.clone();
        }
        let initialize = !self.initialized.contains(&site.key);
        let sites = self.sites.clone();let preference=self.doc.recommendation_source.clone();
        self.job(ctx, "正在加载站点内容…", move |_cancel| {
            Ok(Event::Content(
                if home {
                    homepage(&site, &sites, &state, initialize,&preference)?
                } else {
                    fetch_content(&site, &state, false, initialize)?
                },
                state,
            ))
        });
        self.refreshing_cache = hit;
        self.navigation_return = previous;
        if hit {
            self.notice = "正在后台刷新缓存…".into();
        }
    }
    fn search_query(&mut self, ctx: &egui::Context, path: &Path, query: String) {
        let query = query.trim().to_owned();
        if query.is_empty() {
            return;
        }
        self.pending = None;
        self.more = None;
        self.progress = None;
        self.phase_started = None;
        self.refreshing_cache = false;
        self.navigation_return = None;
        self.remember_catalog();
        if !self.aggregate.active && !self.shown.search {
            self.search_return = Some(self.shown.clone());
            self.doc.last_browse = Some(self.shown.clone());
        }
        self.doc
            .search_history
            .retain(|entry| !entry.eq_ignore_ascii_case(&query));
        self.doc.search_history.insert(0, query.clone());
        self.doc.search_history.truncate(20);
        self.persist(path);
        if self.section==0 {self.browse_return=Some(self.state());}
        self.query = query.clone();self.search_input=query.clone();self.search=true;self.section=5;
        self.error.clear();
        self.status_error.clear();
        self.aggregate.start(
            ctx,
            query,
            &self.sites,
            &self.doc.site,
            self.service.clone(),
        );
    }
    fn clear_current_search(&mut self,ctx:&egui::Context,path:&Path) {
        // Aggregate search does not own the browsing site's navigation state.
        // In particular, a retained search behind the catalog must not cancel
        // the catalog request or restore an earlier site's selection.
        self.aggregate.close();self.search_return=None;
        self.search=false;self.query.clear();self.search_input.clear();self.doc.query.clear();self.doc.search=false;
        if self.section==5{self.browse_return=Some(self.state());}
        self.persist(path);ctx.request_repaint();
    }
    fn load_more(&mut self, ctx: &egui::Context) {
        if self.pending.is_some()
            || self.more.is_some()
            || self.more_blocked
            || self.page >= self.pages
        {
            return;
        }
        let Some(site) = self
            .sites
            .iter()
            .find(|site| site.key == self.shown.site)
            .cloned()
        else {
            return;
        };
        let mut state = self.shown.clone();
        state.page = self.page + 1;
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.more = Some(Pending {
            rx,
            cancel,
            deadline: None,
            kind: "正在加载更多影片…",
            started: std::time::Instant::now(),
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result =
                fetch_content(&site, &state, false, false).map(|value| Event::More(value, state));
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    fn select_section(&mut self,section:u8){
        if self.library_resume.take().is_some(){self.pending=None;}
        if self.section==0&&section!=0{self.browse_return=Some(self.state());}
        let returning=self.section!=0&&section==0;
        self.section=if section==1{self.library_section}else{section};
        self.editing=section==3;
        if section==5 {self.pending=None;self.more=None;self.query=self.search_input.clone();self.search=self.aggregate.active;}
        if returning {self.pending=None;if let Some(state)=self.browse_return.take(){self.apply_state(&state);}}
    }
    fn item_count(&self, aggregate: bool) -> usize {
        match self.section {
            1 => self.doc.favorites.len(),
            2 => self.doc.history.len(),
            _ if aggregate => self.aggregate.item_count(),
            _ => self.list.len(),
        }
    }
    fn item_at(&self, index: usize, aggregate: bool) -> Option<(String, Movie)> {
        match self.section {
            1 => self
                .doc
                .favorites
                .get(index)
                .map(|item| (item.site.clone(), card_movie(&item.movie))),
            2 => self
                .doc
                .history
                .get(index)
                .map(|item| (item.site.clone(), item.movie.clone())),
            _if_aggregate if aggregate => self.aggregate.item_at(index),
            _ => self
                .list
                .get(index)
                .map(|movie| (if movie.feed_site.is_empty(){self.doc.site.clone()}else{movie.feed_site.clone()}, movie.clone())),
        }
    }
    fn open_movie(&mut self, ctx: &egui::Context, path: &Path, site_key:&str,movie: Movie) {
        if movie.recommendation || movie.vod_id.starts_with("msearch:") {
            self.search_query(ctx, path, movie.vod_name.clone());
            return;
        }
        let Some(site) = self.sites.iter().find(|site|site.key==site_key).cloned() else {
            return;
        };
        let initialize = !self.initialized.contains(&site.key);
        self.job(ctx, "正在加载影片详情…", move |_cancel| {
            if initialize {
                site.initialize(25)?;
            }
            Ok(Event::Detail(site.key.clone(),site.request("detail",&json!({"id":movie.vod_id,"ids":[movie.vod_id]}),25)?))
        });
    }
    fn update_failed(&mut self, error: String) {
        self.apply_state(&self.shown.clone());
        self.request_failed(error);
    }
    fn request_failed(&mut self, error: String) {
        self.notice = "更新失败".into();
        self.status_error = error;
        self.error.clear();
    }
    fn commit_content(&mut self, value: &Value, path: &Path) -> Result<(), String> {
        let list = movies(value)?;
        let response_page=self.page;
        let cached_page_limit=self.pages;
        if recommendation_source(&self.sites,&self.doc.site,&self.doc.recommendation_source).is_some_and(|site|site.key==self.doc.site){self.suggestions.update(&self.doc.site,value);}

        self.initialized.insert(self.doc.site.clone());
        self.posters.prune();
        if self.refreshing_cache && list.is_empty() && !self.list.is_empty() {
            return Err(tr("站点未返回内容，继续显示缓存").into());
        }
        self.duplicates.invalidate(true);
        self.catalog_end_confirmed=terminal_catalog_page(value,response_page);
        self.repeated_pages.clear();
        if !self.refreshing_cache {
            self.catalog_pages.clear();
            self.catalog_scroll = 0.0;
            self.restore_scroll = Some(0.0);
        }
        self.catalog_pages.insert(self.page, list);
        self.list = self.catalog_pages.values().flatten().cloned().collect();
        let mut known = HashSet::new();
        self.list.retain(|movie| known.insert(movie_key(movie)));
        if self.refreshing_cache {
            self.page = self
                .catalog_pages
                .keys()
                .next_back()
                .copied()
                .unwrap_or(self.page);
        }
        self.more = None;
        self.more_blocked = false;
        self.catalog_revision = self.catalog_revision.wrapping_add(1);
        self.pages = value["pagecount"]
            .as_u64()
            .or_else(|| value["pagecount"].as_str().and_then(|v| v.parse().ok()))
            .unwrap_or(if self.list.is_empty() {
                self.page as u64
            } else {
                self.page as u64 + 1
            })
            .clamp(1, 100000) as u32;
        if self.refreshing_cache && self.page>response_page && self.pages>response_page {
            // Some spiders report only `requested page + 1`, not a total.
            // Refreshing the first cached page must not strand later pages
            // that are still visible. Keep a next-page probe available.
            self.pages=self.pages.max(cached_page_limit).max(self.page.saturating_add(1)).min(100000);
        }
        if let Some(classes) = value["class"].as_array() {
            self.classes = classes
                .iter()
                .filter_map(|v| {
                    Some((
                        v["type_id"]
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| v["type_id"].to_string()),
                        v["type_name"].as_str()?.to_owned(),
                    ))
                })
                .collect();
        }
        if value.get("class").is_some_and(Value::is_array) {
            // A complete class response replaces this site's definitions,
            // including an explicitly empty home. Category-only replies merge.
            self.filter_definitions = filter_metadata(value, &self.category).unwrap_or(Value::Null);
            let groups=filter_groups(&self.filter_definitions,&self.category);
            self.extend.retain(|key,value|groups.iter().any(|group|group.key==*key&&group.options.iter().any(|(_,option)|option==value)));
            if groups.is_empty(){self.filter_panel_open=false;}
        } else if let Some(filters) = filter_metadata(value, &self.category) {
            merge_filter_metadata(&mut self.filter_definitions, filters, &self.category);
        }
        self.shown = self.state();
        if !self.search {
            self.doc.last_browse = Some(self.shown.clone());
        }
        self.doc.category = self.category.clone();
        self.doc.page = self.page;
        self.doc.query = self.query.clone();
        self.doc.search = self.search;
        self.refreshing_cache = false;
        self.navigation_return = None;
        self.remember_catalog();
        self.persist(path);
        Ok(())
    }
    fn poll(&mut self, ui: &mut egui::Ui, path: &Path) {
        if self.more.as_ref().is_some_and(|job| {
            job.deadline
                .is_some_and(|end| std::time::Instant::now() >= end)
        }) {
            self.more = None;
            self.more_blocked = true;
            self.request_failed(tr("加载超时，请重试或更换站点").into());
            self.notice = "加载失败".into();
        }
        if self.pending.is_some() {
            if let Some(stage) = self.progress.as_ref().and_then(|rx| rx.try_iter().last()) {
                if self.notice != stage {
                    self.notice = stage;
                    self.phase_started = Some(std::time::Instant::now());
                }
            }
        }
        if let Some(event) = self
            .more
            .as_ref()
            .and_then(|pending| match pending.rx.try_recv() {
                Ok(value) => Some(value),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(tr("影视后台任务意外结束").into()))
                }
                Err(_) => None,
            })
        {
            self.more = None;
            match event {
                Ok(Event::More(value, state)) => {
                    if same_catalog(&state, &self.shown) && state.page == self.page + 1 {
                        match movies(&value) {
                            Ok(items) => {
                                self.catalog_end_confirmed=terminal_catalog_page(&value,state.page);
                                let page_items = items.clone();
                                let mut known: HashSet<_> = self.catalog_pages.values().flatten().map(movie_key).collect();
                                let has_new_id=items.iter().any(|movie|!known.contains(&movie_key(movie)));
                                let repeated_loop=repeated_catalog_page(&mut self.repeated_pages,&items,has_new_id,self.catalog_end_confirmed);
                                self.list.extend(items.into_iter().filter(|movie|known.insert(movie_key(movie))));
                                {
                                    self.catalog_pages.insert(state.page, page_items);
                                    self.duplicates.invalidate(false);
                                    self.page = state.page;
                                    self.pages = value["pagecount"]
                                        .as_u64()
                                        .or_else(|| {
                                            value["pagecount"].as_str().and_then(|v| v.parse().ok())
                                        })
                                        .unwrap_or(self.page as u64 + 1)
                                        .clamp(self.page as u64, 100000)
                                        as u32;
                                    if self.catalog_end_confirmed{self.pages=self.page;}
                                    if repeated_loop {
                                        self.more_blocked=true;
                                        self.notice="连续重复分页，已暂停加载".into();
                                        self.status_error=tr("站点连续返回重复分页，请重试加载。").into();
                                    }
                                    self.shown.page = self.page;
                                    self.doc.page = self.page;
                                    self.remember_catalog();
                                    self.persist(path);
                                }
                            }
                            Err(error) => {
                                self.more_blocked = true;
                                self.notice = "更新失败".into();
                                self.status_error = error;
                            }
                        }
                    }
                }
                Err(error) => {
                    self.more_blocked = true;
                    self.notice = "更新失败".into();
                    self.status_error = error;
                }
                _ => {}
            }
        }
        let event = self
            .pending
            .as_ref()
            .and_then(|pending| match pending.rx.try_recv() {
                Ok(value) => Some(value),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("影视后台任务意外结束".into())),
                Err(_) => None,
            });
        let Some(event) = event else {
            if self.pending.as_ref().is_some_and(|job| {
                job.deadline
                    .is_some_and(|end| std::time::Instant::now() >= end)
            }) {
                let updating = self
                    .pending
                    .as_ref()
                    .is_some_and(|job| matches!(job.kind,"正在检查订阅更新…"|"正在恢复订阅缓存…"));
                if let Some(job) = self.pending.as_ref() {
                    runtime::diagnostics::diagnostic(format!("stage=task_timeout subscription={updating} elapsed_ms={}", job.started.elapsed().as_millis()));
                }
                self.pending = None;
                self.progress = None;
                self.phase_started = None;
                self.request_failed(tr("加载超时，请重试或更换站点").into());
                self.notice = if updating {
                    "更新失败"
                } else {
                    "加载失败"
                }
                .into();
            }
            return;
        };
        let updating = self
            .pending
            .as_ref()
            .is_some_and(|job| matches!(job.kind,"正在检查订阅更新…"|"正在恢复订阅缓存…"));
        self.pending = None;
        self.progress = None;
        self.phase_started = None;
        match event {
            Err(e) => {
                self.library_resume=None;
                self.request_failed(e);
                if !updating {
                    self.notice = if self.refreshing_cache {
                        "刷新失败，继续显示缓存"
                    } else {
                        "加载失败"
                    }
                    .into();
                }
                self.refreshing_cache = false;
                self.navigation_return = None;
            }
            Ok(Event::Started(loaded,state))=>self.accept_subscriptions(ui.ctx(),path,loaded,state),
            Ok(Event::InitialContent(value,state,warnings))=>{
                self.subscription_notice(warnings);
                match value {
                    Ok(value)=>{
                        self.apply_state(&state);
                        if let Err(error)=self.commit_content(&value,path){self.error=error;}
                    }
                    Err(error)=>{
                        self.notice="更新失败".into();self.status_error=error;
                        let previous=self.catalog_cache.get(&self.doc.source,&self.shown).or_else(||{
                            self.sites.iter().find(|site|site.key==self.shown.site).and_then(|site|self.catalog_cache.get(&site.source_url,&self.shown))
                        });
                        if let Some(previous)=previous{self.restore_catalog(previous);}else{self.apply_state(&state);self.list.clear();}
                        self.persist(path);
                    }
                }
            }
            Ok(Event::Content(value, state)) => {
                let refreshing = self.refreshing_cache && same_catalog(&state, &self.shown);
                self.apply_state(&state);
                self.refreshing_cache = refreshing;
                if let Err(error) = self.commit_content(&value, path) {
                    self.update_failed(error);
                    if refreshing {
                        self.notice = "刷新失败，继续显示缓存".into();
                        self.refreshing_cache = false;
                        self.navigation_return = None;
                    }
                } else {
                    self.notice = "更新成功".into();
                    self.status_error.clear();
                }
            }
            Ok(Event::Detail(site,value)) => match movies(&value) {
                Ok(items)=>{
                    self.initialized.insert(site.clone());
                    if let Some(movie)=items.into_iter().next(){
                        if self.library_resume.take().is_some(){self.resume_library_movie(ui.ctx(),path,&site,movie);}
                        else{self.set_detail_tab(site,movie);self.notice.clear();self.status_error.clear();}
                    }else{self.library_resume=None;self.error=tr("未找到影片详情").into();self.notice.clear();}
                }
                Err(e)=>{self.library_resume=None;self.error=e;}
            },
            Ok(Event::More(_, _)) => {}

        }
    }
    fn show(&mut self, ui: &mut egui::Ui, path: &Path) {
        self.poll(ui, path);
        if self.section==0 {
            if let Some(site)=self.sites.iter().find(|site|site.key==self.shown.site){
                let pages=&self.catalog_pages;let current=&self.list;
                if let Some(list)=self.duplicates.update(ui.ctx(),site,&self.shown,||if pages.is_empty(){current.clone()}else{pages.values().flatten().cloned().collect()}){self.list=list;}
            }
        }
        if self.aggregate.poll() {
            if self.section==5 {self.query=self.aggregate.query.clone();self.search=self.aggregate.active;}
            self.notice="更新成功".into();self.status_error.clear();
        }
        if !self.aggregate.error.is_empty() {
            let error = std::mem::take(&mut self.aggregate.error);
            self.notice = "更新失败".into();
            self.status_error = error;
        }
        if self.aggregate.running() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        self.posters.poll(ui.ctx());
        let node = crate::node_component::path();
        let node_ready = self.node.is_none() && node.is_some();
        self.node = node;
        if node_ready && self.started && self.pending.is_none() { self.start(ui.ctx(), path); }
        if let Some(deadline)=self.settings_reload{
            if std::time::Instant::now()>=deadline&&self.pending.is_none(){self.load_subscriptions(ui.ctx(),path,None,true);}
            else{ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));}
        }
        if !self.started {
            self.started = true;
            self.start(ui.ctx(), path);
        }
        if self.recommendation_reload&&self.section==0&&self.category.is_empty()&&self.pending.is_none(){self.content(ui.ctx(),true);}
        if self.doc.auto_refresh && !self.doc.subscription_times.is_empty() {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(60));
            if self.pending.is_none() && self.more.is_none() && self.settings_reload.is_none()
                && !self.aggregate.running() && !self.sites.is_empty() && !matches!(self.section,5|6)
                && let Some(id)=subscriptions::due(&self.doc,subscriptions::now(),&self.refresh_attempts) {
                self.start_subscriptions(ui.ctx(),path,Some(id));
            }
        }
        let busy = self.pending.is_some() && !self.refreshing_cache;
        ui.horizontal_wrapped(|ui| {
            if self.title_editing {
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.title_input)
                        .font(egui::TextStyle::Heading)
                        .desired_width(180.0)
                        .id_salt("tvbox_project_title"),
                );
                let focusing = std::mem::take(&mut self.title_focus);
                if focusing {
                    input.request_focus();
                    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), input.id) {
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(self.title_input.chars().count()),
                            )));
                        state.store(ui.ctx(), input.id);
                    }
                }
                let finished = !focusing
                    && (input.lost_focus()
                        || (input.has_focus()
                            && ui.input(|i| {
                                i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)
                            })));
                if input.changed() || finished {
                    let title = if self.title_input.trim().is_empty() {
                        "TvBox"
                    } else {
                        self.title_input.trim()
                    };
                    if self.doc.title != title {
                        self.doc.title = title.to_owned();
                        self.persist(path);
                    }
                }
                if finished {
                    self.title_editing = false;
                    input.surrender_focus();
                }
            } else if ui
                .add(
                    egui::Label::new(egui::RichText::new(&self.doc.title).heading())
                        .sense(egui::Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::Text)
                .on_hover_text(tr("点击编辑工程标题"))
                .clicked()
            {
                self.title_input = self.doc.title.clone();
                self.title_editing = true;
                self.title_focus = true;
                ui.ctx().request_repaint();
            }
            ui.add_enabled_ui(!busy, |ui| {
                for (index,label) in [(0,"影视"),(5,"搜索"),(1,"过刻"),(3,"设置"),(4,"站点管理")] {
                    let selected=if index==1{matches!(self.section,1|2)}else{self.section==index};
                    if ui.selectable_label(selected,tr(label)).clicked(){self.select_section(index);}
                    if index==5 {if let Some((_,movie))=&self.detail_tab {
                        let title=movie.vod_name.clone();
                        let text=egui::RichText::new(&title);
                        let title_width=(ui.painter().layout_no_wrap(title.clone(),egui::TextStyle::Button.resolve(ui.style()),ui.visuals().text_color()).size().x+ui.spacing().button_padding.x*2.0).min(150.0);
                        if ui.add_sized([title_width,ui.spacing().interact_size.y],egui::Button::new(text).selected(self.section==6).frame(self.section!=6).stroke(if self.section!=6{egui::Stroke::new(1.0_f32,egui::Color32::WHITE)}else{egui::Stroke::NONE}).truncate()).on_hover_text(&title).clicked(){self.select_section(6);}
                    }}
                }
            });
            let status = if self.pending.as_ref().is_some_and(|job|job.kind=="正在下载 Node.js…") {
                format!("{:.0}s",self.phase_started.map_or(0.0,|started|started.elapsed().as_secs_f64()))
            } else if self.pending.is_some() {
                format!(
                    "{} · {:.0}s",
                    tr(&self.notice),
                    self.phase_started
                        .map_or(0.0, |started| started.elapsed().as_secs_f64())
                )
            } else if !self.status_error.is_empty() {
                tr(&self.notice).to_owned()
            } else if self.more.is_some() {
                tr("正在加载更多影片…").to_owned()
            } else if self.aggregate.running() {
                tr("正在搜索影片…").to_owned()
            } else if self.posters.active > 0 {
                tr("正在加载海报…").to_owned()
            } else {
                tr(&self.notice).to_owned()
            };
            if !status.is_empty() {
                let color = if self.notice=="部分订阅更新失败" {
                    ui.visuals().warn_fg_color
                } else if !self.status_error.is_empty() {
                    ui.visuals().error_fg_color
                } else {
                    ui.visuals().weak_text_color()
                };
                ui.colored_label(color, status)
                    .on_hover_text(tr(&self.status_error));
                if !self.status_error.is_empty()&&self.pending.is_none()&&self.more.is_none()
                    &&ui.button(tr("重连当前订阅")).on_hover_text(tr("重连当前订阅。JS 服务优先从校验通过的缓存启动，缓存不可用时再在线更新。")).clicked(){
                    let source=self.selected().map(|site|site.subscription).filter(|source|!source.is_empty());
                    self.load_subscriptions(ui.ctx(),path,source,true);
                }
                if self
                    .pending
                    .as_ref()
                    .or(self.more.as_ref())
                    .is_some_and(|job| {
                        job.kind != "正在下载 Node.js…"
                            && job.started.elapsed() >= std::time::Duration::from_secs(10)
                    })
                    && ui.button(tr("停止加载")).clicked()
                {
                    self.stop_loading();
                }
            }
            if !self.sites.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    self.search_controls(ui,path,busy,200.0);
                });
            }
        });
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, tr(&self.error));
        }
        if self.pending.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        ui.separator();
        if self.section==3||self.editing{self.settings(ui,path,busy);return;}
        if self.section==4{self.station_settings(ui,path,busy);return;}
        if self.sites.is_empty() && self.section == 0 {
            return;
        }
        if self.section==6 {
            if let Some((site,movie))=self.detail_tab.clone(){self.details(ui,path,&site,&movie,busy);}
            return;
        }
        if self.section==5 && !self.aggregate.active {
            ui.horizontal(|ui|{
                let available=ui.available_width();
                let button_width=ui.painter().layout_no_wrap(tr("搜索").to_owned(),egui::TextStyle::Button.resolve(ui.style()),ui.visuals().text_color()).size().x+ui.spacing().button_padding.x*2.0;
                let field_width=(available-button_width-ui.spacing().item_spacing.x).max(60.0);
                self.search_controls(ui,path,busy,if available<=400.0{field_width}else{field_width.min(320.0)});
            });
            ui.add_space(8.0);self.search_home(ui,path);return;
        }
        let aggregate = self.section == 5 && self.aggregate.active;
        if aggregate {
            let height = ui.available_height().max(120.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(165.0, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        self.aggregate.sidebar(ui);
                    },
                );
                ui.separator();
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.catalog(ui, path, busy, true),
                );
            });
        } else {
            self.catalog(ui, path, busy, false);
        }
    }
    fn search_controls(&mut self,ui:&mut egui::Ui,path:&Path,busy:bool,width:f32) {
        ui.add_enabled_ui(!busy,|ui| {
            let right_to_left=ui.layout().main_dir()==egui::Direction::RightToLeft;
            let clicked=right_to_left && ui.button(tr("搜索")).clicked();
            let input_id=ui.id().with("film_search_text");
            let mut frame=egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).stroke(ui.visuals().widgets.inactive.bg_stroke).corner_radius(ui.visuals().widgets.inactive.corner_radius).inner_margin(egui::Margin::symmetric(4,2));
            if ui.memory(|memory|memory.has_focus(input_id)){frame.stroke=ui.visuals().selection.stroke;}
            let (input,clear)=frame.show(ui,|ui|{
                ui.set_width((width-8.0).max(50.0));ui.spacing_mut().item_spacing.x=1.0;
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center),|ui|{
                    let input=ui.add(egui::TextEdit::singleline(&mut self.search_input).id(input_id).frame(egui::Frame::NONE).margin(egui::Margin::ZERO).hint_text(tr("搜索影片")).desired_width((width-28.0).max(40.0)));
                    let clear=ui.add_enabled_ui(!self.search_input.is_empty()||self.aggregate.active,|ui|{
                        let response=ui.add_sized([18.0,18.0],egui::Button::new("").frame(false));
                        crate::icons::paint(ui,crate::icons::Icon::Close,response.rect.shrink(3.0),ui.visuals().text_color());
                        response.on_hover_text(tr("清除当前搜索")).clicked()
                    }).inner;(input,clear)
                }).inner
            }).inner;
            let submit=clicked || (!right_to_left&&ui.button(tr("搜索")).clicked()) || input.lost_focus()&&ui.input(|input|input.key_pressed(egui::Key::Enter));
            let (chosen,clear_history,remove)=if right_to_left {search::history_popup(ui,&input,&self.doc.search_history)} else {Default::default()};
            if let Some(index)=remove {self.doc.search_history.remove(index);self.persist(path);}
            if clear_history{self.doc.search_history.clear();self.persist(path);}
            if clear {input.surrender_focus();egui::Popup::close_all(ui.ctx());self.clear_current_search(ui.ctx(),path);}
            else if let Some(query)=chosen{input.surrender_focus();egui::Popup::close_all(ui.ctx());self.search_query(ui.ctx(),path,query);}
            else if submit {input.surrender_focus();egui::Popup::close_all(ui.ctx());self.search_query(ui.ctx(),path,self.search_input.clone());}
        });
    }
    fn search_home(&mut self,ui:&mut egui::Ui,path:&Path){
        if let Some(site)=recommendation_source(&self.sites,&self.doc.site,&self.doc.recommendation_source){self.suggestions.ensure(ui.ctx(),site,recommendation_source(&self.sites,&self.doc.site,""));}
        let (chosen,clear,remove)=self.suggestions.show(ui,&self.doc.search_history);
        if let Some(index)=remove {self.doc.search_history.remove(index);self.persist(path);}
        if clear {self.doc.search_history.clear();self.persist(path);}
        if let Some(query)=chosen {self.search_query(ui.ctx(),path,query);}
    }
    fn catalog(&mut self, ui: &mut egui::Ui, path: &Path, busy: bool, aggregate: bool) {
        if matches!(self.section,1|2){
            ui.add_enabled_ui(!busy,|ui|ui.horizontal(|ui|{
                for (section,label,count) in [(2,"观看历史",self.doc.history.len()),(1,"收藏",self.doc.favorites.len())]{
                    if ui.selectable_label(self.section==section,format!("{}（{}）",tr(label),count)).clicked(){
                        self.section=section;self.library_section=section;self.doc.library_section=section;self.persist(path);
                    }
                }
            }));ui.separator();
        }
        if self.section == 0 && !aggregate {
            let groups = filter_groups(&self.filter_definitions, &self.category);
            if groups.is_empty(){self.filter_panel_open=false;}
            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal_wrapped(|ui| {
                    self.site_selector(ui, busy);
                    if ui
                        .selectable_label(!self.search && self.category.is_empty(), tr("主页"))
                        .clicked()
                    {
                        self.category.clear();
                        self.filter_panel_open = false;
                        self.extend.clear();
                        self.search = false;
                        self.page = 1;
                        self.content(ui.ctx(), true);
                    }
                    let mut chosen = None;
                    let classes = self.classes.clone();
                    for (id, name) in &classes {
                        let selected = !self.search && self.category == *id;
                        if selected && show_filter_icon(&groups) {
                            let padding = ui.spacing().button_padding;
                            let font = egui::TextStyle::Button.resolve(ui.style());
                            let galley = ui.painter().layout_no_wrap(name.clone(), font, ui.visuals().text_color());
                            let icon_size = galley.size().y * 0.9;
                            let gap = 3.0;
                            let content_width = galley.size().x + gap + icon_size;
                            let desired = egui::vec2(
                                content_width + padding.x * 2.0,
                                (galley.size().y + padding.y * 2.0).max(ui.spacing().interact_size.y),
                            );
                            let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
                            let visuals = ui.style().interact_selectable(&response, true);
                            if ui.is_rect_visible(rect) && (selected || response.hovered() || response.has_focus()) {
                                ui.painter().rect(
                                    rect.expand(visuals.expansion),
                                    visuals.corner_radius,
                                    visuals.weak_bg_fill,
                                    visuals.bg_stroke,
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let left = rect.center().x - content_width * 0.5;
                            let text_pos = egui::pos2(left, rect.center().y - galley.size().y * 0.5);
                            ui.painter().galley(text_pos, galley, visuals.text_color());
                            let icon_rect = egui::Rect::from_center_size(
                                egui::pos2(left + content_width - icon_size * 0.5, rect.center().y),
                                egui::Vec2::splat(icon_size),
                            );
                            crate::icons::paint(ui, crate::icons::Icon::Filter, icon_rect, visuals.text_color());
                            if response.clicked() {
                                if response.interact_pointer_pos().is_some_and(|pos| icon_rect.expand(2.0).contains(pos)) {
                                    self.filter_panel_open = !self.filter_panel_open;
                                } else {
                                    chosen = Some(id.clone());
                                }
                            }
                            response.on_hover_text(tr("筛选"));
                        } else if ui.selectable_label(selected, name).clicked() {
                            chosen = Some(id.clone());
                        }
                    }
                    if let Some(id) = chosen {
                        self.filter_panel_open = false;
                        self.category = id;
                        self.extend.clear();
                        self.search = false;
                        self.page = 1;
                        self.content(ui.ctx(), false);
                    }
                });
            });
            if self.filter_panel_open {
                let mut changed = None;
                let mut clear_all = false;
                let position=ui.cursor().min;
                let width=ui.available_width();
                let height=(ui.clip_rect().bottom()-position.y-16.0).clamp(0.0,220.0);
                let [r,g,b,_]=ui.visuals().window_fill.to_srgba_unmultiplied();
                let frame=egui::Frame::popup(ui.style()).fill(egui::Color32::from_rgba_unmultiplied(r,g,b,210));
                let content_width=(width-frame.inner_margin.sum().x-frame.stroke.width*2.0).max(0.0);
                // Foreground Area owns its hit region but reserves no catalog
                // layout space. Keep text opaque while only its backdrop fades.
                egui::Area::new(ui.id().with("film_filter_overlay"))
                    .order(egui::Order::Foreground).fixed_pos(position)
                    .movable(false).sense(egui::Sense::click()).fade_in(false)
                    .show(ui.ctx(),|ui|frame.show(ui, |ui| {
                    ui.set_width(content_width);
                    ui.set_max_height(height);
                    let footer_height=ui.spacing().interact_size.y+ui.spacing().item_spacing.y;
                    egui::ScrollArea::vertical().max_height((height-footer_height).max(0.0)).show(ui, |ui| {
                        if groups.is_empty() {
                            ui.weak(tr("站点暂未返回此分类的筛选选项"));
                        }
                        for group in &groups {
                            ui.horizontal_wrapped(|ui| {
                                ui.strong(&group.name);
                                for (label, value) in &group.options {
                                    let selected = self.extend.get(&group.key) == Some(value);
                                    if ui.selectable_label(selected, label).clicked() {
                                        changed = Some((group.key.clone(), value.clone(), selected));
                                    }
                                }
                            });
                        }
                    });
                    ui.horizontal(|ui|{
                        ui.set_min_height(ui.spacing().interact_size.y);
                        if ui.add(egui::Button::new(tr("收起过滤器")).truncate()).on_hover_text(tr("收起过滤器")).clicked(){self.filter_panel_open=false;}
                        if ui.add_enabled(!self.extend.is_empty(),egui::Button::new(tr("清除全部筛选")).truncate()).on_hover_text(tr("清除全部筛选")).clicked(){clear_all=true;}
                    });
                }));
                if clear_all {
                    self.extend.clear();
                    self.filter_panel_open = false;
                    self.page = 1;
                    self.content(ui.ctx(), false);
                } else if let Some((key, value, selected)) = changed {
                    if selected { self.extend.remove(&key); } else { self.extend.insert(key, value); }
                    self.page = 1;
                    self.content(ui.ctx(), false);
                }
            }
            ui.add_space(10.0);
        }

        let count = self.item_count(aggregate);
        if count == 0 {
            ui.weak(tr("暂无内容，请选择分类或搜索影片"));
            if aggregate&&self.aggregate.has_more()&&ui.add_enabled(!self.aggregate.running(),egui::Button::new(tr("继续搜索其他页"))).clicked(){self.aggregate.retry();self.aggregate.load_more(ui.ctx(),self.service.clone());}
        }
        let available = (ui.available_width() - 18.0).max(48.0);
        let columns = ((available / 148.0).floor() as usize).clamp(1, 12);
        let width = ((available - 8.0 * (columns - 1) as f32) / columns as f32).max(48.0);
        let poster_height = width * 1.5;
        let rows = count.div_ceil(columns);
        let mut clicked = None;
        let mut remove_history = None;
        let mut tail = false;
        let mut bottom = false;
        let show_end=self.section==0&&!aggregate&&count>0&&self.catalog_end_confirmed
            &&self.pending.is_none()&&self.more.is_none()&&!self.more_blocked;
        let footer_height=ui.spacing().interact_size.y;
        let footer_rect=egui::Rect::from_min_max(
            egui::pos2(ui.min_rect().left(),ui.max_rect().bottom()-footer_height),
            ui.max_rect().right_bottom(),
        );
        let scroll_height=(footer_rect.top()-ui.cursor().top()-ui.spacing().item_spacing.y).max(0.0);
        let output=ui.scope(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 14.0);
            let mut scroll = egui::ScrollArea::vertical()
                .id_salt((
                    "tvbox_virtual",
                    catalog_cache::key(&self.doc.source, &self.shown),
                    self.section,
                    aggregate,
                ))
                .max_height(scroll_height)
                .auto_shrink([false, false]);
            if self.section == 0 && !aggregate {
                if let Some(offset) = self.restore_scroll.take() {
                    scroll = scroll.vertical_scroll_offset(offset);
                }
            }
            let output = scroll.show_rows(ui, poster_height, rows, |ui, range| {
                tail = range.end >= rows;
                let urls=(range.start*columns..((range.end+1)*columns).min(count))
                    .filter_map(|index|self.item_at(index,aggregate).map(|(_,movie)|movie.vod_pic)).collect();
                self.posters.prepare(ui.ctx(),urls);
                let ready:Vec<bool>=range.clone().map(|row|{
                    let urls=(row*columns..((row+1)*columns).min(count))
                        .filter_map(|index|self.item_at(index,aggregate).map(|(_,movie)|movie.vod_pic)).collect();
                    self.posters.row_ready(ui.ctx(),urls)
                }).collect();
                egui::Grid::new("tvbox_visible_movies")
                    .num_columns(columns)
                    .spacing([8.0, 14.0])
                    .show(ui, |ui| {
                        for index in range.start * columns..(range.end * columns).min(count) {
                            let Some((site, movie)) = self.item_at(index, aggregate) else {
                                continue;
                            };
                            let (site, movie) = (&site, &movie);
                            let revealed=ready[index/columns-range.start];
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, poster_height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    let response = if revealed {ui.add_enabled(
                                        !busy,
                                        egui::Button::new("")
                                            .min_size(egui::vec2(width, poster_height))
                                            .corner_radius(8),
                                    )}else{ui.allocate_response(egui::vec2(width,poster_height),egui::Sense::hover())};
                                    let bounds = response.rect;
                                    if revealed && ui.is_rect_visible(bounds) {
                                        if let Some(texture) =
                                            self.posters.get(ui.ctx(), &movie.vod_pic)
                                        {
                                            egui::Image::new((texture.id(), texture.size_vec2()))
                                                .uv(poster_uv(texture.size_vec2(), bounds.size()))
                                                .corner_radius(8)
                                                .paint_at(ui, bounds);
                                        } else {
                                            poster_placeholder(ui, bounds);
                                        }
                                        let mut job = egui::text::LayoutJob::simple(
                                            movie.vod_name.clone(),
                                            egui::FontId::proportional(14.0),
                                            egui::Color32::WHITE,
                                            width - 12.0,
                                        );
                                        job.wrap.max_rows = 3;
                                        job.halign = egui::Align::Center;
                                        let title = ui.painter().layout_job(job);
                                        let title_height = (title.size().y + 8.0).max(28.0);
                                        let title_rect = egui::Rect::from_min_max(
                                            egui::pos2(
                                                bounds.left(),
                                                bounds.bottom() - title_height,
                                            ),
                                            bounds.max,
                                        );
                                        ui.painter().rect_filled(
                                            title_rect,
                                            egui::CornerRadius {
                                                nw: 0,
                                                ne: 0,
                                                sw: 8,
                                                se: 8,
                                            },
                                            egui::Color32::from_black_alpha(170),
                                        );
                                        ui.painter().with_clip_rect(title_rect).galley(
                                            egui::pos2(
                                                title_rect.center().x,
                                                title_rect.top() + 4.0,
                                            ),
                                            title,
                                            egui::Color32::WHITE,
                                        );
                                        if self.section == 1
                                            || self.section == 2
                                            || aggregate
                                            || movie.recommendation
                                        {
                                            let saved = if self.section == 1 {
                                                &self.doc.favorites
                                            } else {
                                                &self.doc.history
                                            };
                                            let entry = saved.iter().find(|entry| {
                                                entry.site == *site
                                                    && entry.movie.vod_id == movie.vod_id
                                            });
                                            let source_name = entry
                                                .map(|entry| entry.site_name.as_str())
                                                .filter(|name| !name.is_empty())
                                                .or_else(|| {
                                                    self.sites
                                                        .iter()
                                                        .find(|entry| entry.key == *site)
                                                        .map(|entry| entry.name.as_str())
                                                })
                                                .unwrap_or(site);
                                            let name = if movie.recommendation {
                                                tr("豆瓣推荐")
                                            } else {
                                                source_name
                                            };
                                            let maximum = (width
                                                - if matches!(self.section, 1 | 2) {
                                                    36.0
                                                } else {
                                                    8.0
                                                })
                                            .max(20.0);
                                            let mut job = egui::text::LayoutJob::simple(
                                                name.to_owned(),
                                                egui::TextStyle::Body.resolve(ui.style()),
                                                egui::Color32::WHITE,
                                                (maximum - 8.0).max(1.0),
                                            );
                                            job.wrap.max_rows = 1;
                                            job.wrap.break_anywhere = true;
                                            let text = ui.painter().layout_job(job);
                                            let badge = egui::Rect::from_min_size(
                                                bounds.min + egui::vec2(4.0, 4.0),
                                                egui::vec2(
                                                    (text.size().x + 8.0).min(maximum),
                                                    23.0,
                                                ),
                                            );
                                            let painter = ui
                                                .painter()
                                                .with_clip_rect(badge.intersect(ui.clip_rect()));
                                            painter.rect_filled(
                                                badge,
                                                4,
                                                egui::Color32::from_black_alpha(180),
                                            );
                                            painter.galley(
                                                egui::pos2(
                                                    badge.left() + 4.0,
                                                    badge.center().y - text.size().y / 2.0,
                                                ),
                                                text,
                                                egui::Color32::WHITE,
                                            );
                                            ui.interact(
                                                badge,
                                                ui.id().with(("tvbox_source_badge", index)),
                                                egui::Sense::hover(),
                                            )
                                            .on_hover_text(name);
                                        }
                                        let last_seen = if self.section == 2 {
                                            self.doc
                                                .episodes
                                                .get(&episodes::key(site, &movie.vod_id))
                                                .map(|preferences| {
                                                    preferences
                                                        .lock()
                                                        .unwrap_or_else(|e| e.into_inner())
                                                        .clone()
                                                })
                                                .filter(|preferences| {
                                                    preferences.watched
                                                        && movie.vod_play_url.contains('#')
                                                })
                                                .map(|preferences| {
                                                    let name = episodes::history_label(
                                                        &preferences.watched_name,
                                                        preferences.watched_episode,
                                                    );
                                                    tr("上次看到{0}").replace("{0}", &name)
                                                })
                                        } else {
                                            None
                                        };
                                        let raw_remark =
                                            last_seen.as_deref().unwrap_or(&movie.vod_remarks);
                                        if !raw_remark.is_empty() {
                                            let remark = raw_remark
                                                .strip_prefix("评分:")
                                                .or_else(|| raw_remark.strip_prefix("评分："))
                                                .unwrap_or(raw_remark)
                                                .trim();
                                            let font = egui::FontId::proportional(13.0);
                                            let badge_width = (ui
                                                .painter()
                                                .layout_no_wrap(
                                                    remark.into(),
                                                    font,
                                                    egui::Color32::WHITE,
                                                )
                                                .size()
                                                .x
                                                + 12.0)
                                                .min(width - 12.0);
                                            let badge = egui::Rect::from_min_size(
                                                egui::pos2(
                                                    bounds.left() + 4.0,
                                                    title_rect.top() - 26.0,
                                                ),
                                                egui::vec2(badge_width, 23.0),
                                            );
                                            ui.painter().rect_filled(
                                                badge,
                                                4,
                                                egui::Color32::from_black_alpha(180),
                                            );
                                            ui.put(
                                                badge.shrink2(egui::vec2(4.0, 1.0)),
                                                egui::Label::new(
                                                    egui::RichText::new(remark)
                                                        .color(egui::Color32::WHITE),
                                                )
                                                .truncate(),
                                            );
                                        }
                                    }
                                    let close = egui::Rect::from_min_size(
                                        egui::pos2(bounds.right() - 27.0, bounds.top() + 4.0),
                                        egui::vec2(23.0, 23.0),
                                    );
                                    let over_close = matches!(self.section, 1 | 2)
                                        && ui.input(|input| {
                                            input
                                                .pointer
                                                .interact_pos()
                                                .is_some_and(|pos| close.contains(pos))
                                        });
                                    if response.on_hover_text(&movie.vod_name).clicked()
                                        && !over_close
                                    {
                                        clicked = Some((site.clone(), movie.clone()));
                                    }
                                    if revealed && matches!(self.section, 1 | 2) {
                                        let remove = ui.interact(
                                            close,
                                            ui.id().with(("tvbox_remove", index)),
                                            egui::Sense::click(),
                                        );
                                        ui.painter().circle_filled(
                                            close.center(),
                                            close.width() / 2.0,
                                            if remove.hovered() {
                                                egui::Color32::from_rgb(220, 60, 60)
                                            } else {
                                                egui::Color32::from_rgb(190, 45, 45)
                                            },
                                        );
                                        crate::icons::paint(
                                            ui,
                                            crate::icons::Icon::Close,
                                            close.shrink(6.0),
                                            egui::Color32::WHITE,
                                        );
                                        if remove
                                            .on_hover_text(tr(if self.section == 1 {
                                                "取消收藏"
                                            } else {
                                                "删除历史记录"
                                            }))
                                            .clicked()
                                        {
                                            remove_history =
                                                Some((site.clone(), movie.vod_id.clone()));
                                        }
                                    }
                                },
                            );

                            if (index + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
            if self.section == 0 && !aggregate {
                self.catalog_scroll = output.state.clamped_offset().y;
            }
            bottom=output.state.clamped_offset().y+output.inner_rect.height()>=output.content_size.y-2.0;
            output
        }).inner;
        if let Some((site, id)) = remove_history {
            self.remove_library_entry(path,&site,&id,self.section==1);
        }
        if let Some((site, movie)) = clicked {
            if matches!(self.section,1|2){
                if activate_library_tab(ui.ctx(),path,&site,&movie.vod_id){return;}
            }
            if self.sites.iter().any(|s| s.key == site) {
                self.library_resume = matches!(self.section,1|2).then(||(site.clone(),movie.vod_id.clone()));
                self.open_movie(ui.ctx(),path,&site,movie);
            } else {
                self.error = tr("该影片的站点已不在当前订阅中").into();
            }
        }

        if tail && count > 0 && matches!(self.section,0|5) && !busy {
            if aggregate {
                self.aggregate.load_more(ui.ctx(), self.service.clone());
            } else if !self.category.is_empty() || self.search {
                self.load_more(ui.ctx());
            }
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer_rect),|ui| {ui.horizontal(|ui| {
            ui.weak(tr("已加载 {0} 部").replace("{0}", &count.to_string()));
            if aggregate {
                if self.aggregate.has_retry() && ui.button(tr("重试加载")).clicked() {
                    self.aggregate.retry();
                }
            } else if self.more_blocked && ui.button(tr("重试加载")).clicked() {
                self.more_blocked = false;
                self.repeated_pages.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                if output.state.clamped_offset().y>1.0&&ui.button(tr("回到顶部")).clicked(){
                    egui::scroll_area::State::default().store(ui.ctx(),output.id);
                    if self.section==0&&!aggregate{self.catalog_scroll=0.0;self.restore_scroll=None;}
                    ui.ctx().request_repaint();
                }
            });
        });
            if show_end&&bottom {
                ui.painter().with_clip_rect(footer_rect).text(
                    footer_rect.center(),egui::Align2::CENTER_CENTER,tr("人家也是有底线的"),
                    egui::TextStyle::Body.resolve(ui.style()),ui.visuals().weak_text_color(),
                );
            }
        });
    }
    fn site_selector(&mut self, ui: &mut egui::Ui, busy: bool) {
        let name = self
            .sites
            .iter()
            .find(|s| s.key == self.doc.site)
            .map(|s| s.name.as_str())
            .unwrap_or("");
        let retained = self
            .sites
            .iter()
            .find(|site| site.key == self.doc.site)
            .is_some_and(|site| site.retained);
        let label = format!(
            "{}：{}{}    ",
            tr("站点"),
            name,
            if retained {
                format!(" · {}", tr("历史保留"))
            } else {
                String::new()
            }
        );
        let mut selected = None;
        ui.add_enabled_ui(!busy, |ui| {
            let menu = ui.button(label);
            let popup=ui.scope_id().with("tvbox_site_picker");
            if menu.clicked(){egui::Popup::toggle_id(ui.ctx(),popup);}
            crate::egui_compat::popup_below_widget(ui,popup,&menu,egui::PopupCloseBehavior::CloseOnClickOutside,|ui| {
                let available = (ui.ctx().content_rect().width() - 48.0).max(240.0);
                let width = available.min(720.0);
                let columns = if width >= 600.0 { 4 } else { 3 };
                ui.set_width(width);
                ui.horizontal(|ui| {
                    let count = self.sites.iter().filter(|site| {
                        site_match(&site.name, &self.site_filter)
                            .or_else(|| site_match(&site.key, &self.site_filter))
                            .is_some()
                    }).count();
                    let row_height=ui.spacing().interact_size.y.max(ui.text_style_height(&egui::TextStyle::Body))+10.0;
                    let count_text=format!("{} / {}",count,self.sites.len());
                    let font=egui::TextStyle::Body.resolve(ui.style());
                    let text_width=ui.painter().layout_no_wrap(count_text.clone(),font.clone(),ui.visuals().text_color()).size().x;
                    let (rect,_)=ui.allocate_exact_size(egui::vec2(text_width.max(48.0),row_height),egui::Sense::hover());
                    ui.painter().text(rect.center(),egui::Align2::CENTER_CENTER,count_text,font,ui.visuals().text_color());
                    let input_width = (ui.available_width() - 16.0).max(80.0);
                    let frame = egui::Frame::new()
                        .fill(ui.visuals().extreme_bg_color)
                        .stroke(egui::Stroke::new(1.0, ui.visuals().text_color().gamma_multiply(0.5)))
                        .corner_radius(4.0)
                        .inner_margin(egui::vec2(6.0, 4.0));
                    let input = frame.show(ui, |ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.site_filter)
                            .hint_text(tr("搜索站点"))
                            .margin(egui::Margin::ZERO)
                            .min_size(egui::vec2(0.0,row_height-10.0))
                            .frame(egui::Frame::NONE)
                            .desired_width(input_width))
                    });
                    if input.inner.has_focus() {
                        ui.painter().rect_stroke(input.response.rect, 4.0,
                            ui.visuals().selection.stroke, egui::StrokeKind::Inside);
                    }
                });
                let mut matches: Vec<_> = self
                    .sites
                    .iter()
                    .filter_map(|site| {
                        site_match(&site.name, &self.site_filter)
                            .or_else(|| site_match(&site.key, &self.site_filter))
                            .map(|score| (score, site))
                    })
                    .collect();
                matches.sort_by_key(|(score, _)| *score);
                let height = (ui.ctx().content_rect().height() * 0.55).clamp(120.0, 420.0);
                egui::ScrollArea::vertical()
                    .id_salt("tvbox_site_choices")
                    .max_height(height)
                    .min_scrolled_height(height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if matches.is_empty() {
                            ui.weak(tr("没有匹配的站点"));
                        }
                        let cell = (width - 8.0 * (columns - 1) as f32 - 18.0) / columns as f32;
                        egui::Grid::new("tvbox_site_grid")
                            .num_columns(columns)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                for (index, (_, site)) in matches.iter().enumerate() {
                                    if ui
                                        .add_sized(
                                            [cell, 30.0],
                                            egui::Button::new(if site.retained{format!("{} · {}",site.name,tr("历史保留"))}else{site.name.clone()})
                                                .selected(site.key == self.doc.site)
                                                .truncate(),
                                        )
                                        .on_hover_text(if site.retained{format!("{}\n{}",site.name,tr("当前订阅未返回或未启用，已保留旧配置；接口是否可用取决于源服务。"))}else{site.name.clone()})
                                        .clicked()
                                    {
                                        selected = Some(site.key.clone());
                                        egui::Popup::close_id(ui.ctx(),popup);
                                    }
                                    if (index + 1) % columns == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            });
            let center = egui::pos2(menu.rect.right() - 7.0, menu.rect.center().y);
            let color = ui.style().interact(&menu).fg_stroke.color;
            ui.painter().add(egui::Shape::convex_polygon(
                vec![center + egui::vec2(-3.0, -2.0), center + egui::vec2(3.0, -2.0), center + egui::vec2(0.0, 2.0)],
                color,
                egui::Stroke::NONE,
            ));
        });
        if let Some(site) = selected {
            self.doc.site = site;
            self.category.clear();
            self.filter_panel_open = false;
            self.extend.clear();
            self.search = false;
            self.section = 0;
            self.page = 1;
            self.content(ui.ctx(), true);
        }
    }
    fn set_detail_tab(&mut self,site:String,movie:Movie){
        if let Some(preferences)=self.doc.episodes.get(&episodes::key(&site,&movie.vod_id)){episodes::migrate_preferences(&movie,preferences);}
        let preferences=self.doc.episodes.get(&episodes::key(&site,&movie.vod_id)).map(|p|p.lock().unwrap_or_else(|e|e.into_inner()).clone()).unwrap_or_default();
        self.detail_line=preferences.line;self.detail_range=preferences.episode/40;
        self.detail_tab=Some((site,movie));self.description_expanded=false;self.select_section(6);
    }
    fn begin_playback(&mut self,ctx:&egui::Context,path:&Path,site_key:&str,movie:&Movie,preferences:episodes::SharedPreferences,line:usize,episode:usize){
        if let Some(site)=self.sites.iter().find(|site|site.key==site_key).cloned(){
            let entries=episodes::lines(movie);let Some((_,episodes))=entries.get(line)else{return;};let Some((name,_))=episodes.get(episode)else{return;};
            let title=format!("{} · {}",movie.vod_name,name);
            let mut player=EpisodePlayer::new(path,site,movie.clone(),preferences,line,episode);
            player.set_auto_switch(episodes::auto_switch_setting(ctx,path,self.doc.auto_switch_lines));
            player.batch_threads=episodes::batch_setting(ctx,path,self.doc.batch_threads);
            player.restore_saved_position();
            let key=player.tab_key();let lease=player.lease();player.start_resolution(ctx);
            ctx.data_mut(|data|data.insert_temp(egui::Id::new("tvbox_play"),Playback{title,key:Some(key),lease,player:Some(Arc::new(std::sync::Mutex::new(player))),..Default::default()}));
            self.notice.clear();
        }
    }
    fn resume_library_movie(&mut self,ctx:&egui::Context,path:&Path,site_key:&str,movie:Movie){

        let preferences=self.doc.episodes.entry(episodes::key(site_key,&movie.vod_id)).or_insert_with(||Arc::new(std::sync::Mutex::new(episodes::Preferences::default()))).clone();
        if let Some((line,episode))=episodes::resume_selection(&movie,&preferences){self.begin_playback(ctx,path,site_key,&movie,preferences,line,episode);}
        else {self.error=tr("未找到影片详情").into();self.notice.clear();}
    }
    fn details(&mut self, ui: &mut egui::Ui, path: &Path, site_key:&str,movie: &Movie, busy: bool) {
        let pref_key = episodes::key(site_key, &movie.vod_id);
        let preferences = self
            .doc
            .episodes
            .entry(pref_key.clone())
            .or_insert_with(|| Arc::new(std::sync::Mutex::new(episodes::Preferences::default())))
            .clone();
        preferences
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .favorite = self
            .doc
            .favorites
            .iter()
            .any(|entry| entry.site == site_key && entry.movie.vod_id == movie.vod_id);
        let bounds = ui.available_rect_before_wrap();
        let footer_id = ui
            .id()
            .with(("tvbox_detail_footer_height", bounds.width().round() as i32));
        let footer_height = ui
            .ctx()
            .data(|data| data.get_temp::<f32>(footer_id))
            .unwrap_or_else(|| episodes::settings_height(bounds.width()))
            .min(bounds.height());
        let footer = egui::Rect::from_min_max(
            egui::pos2(bounds.left(), bounds.bottom() - footer_height),
            bounds.max,
        );
        let footer_result = ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            ui.separator();
            episodes::settings_ui(ui, path, &pref_key, &preferences, None, None);
        });
        let measured = (footer_result.response.rect.height() + 4.0).max(28.0);
        if (measured - footer_height).abs() > 1.0 {
            ui.ctx()
                .data_mut(|data| data.insert_temp(footer_id, measured));
            ui.ctx().request_repaint();
        }
        let middle =
            egui::Rect::from_min_max(bounds.min, egui::pos2(bounds.right(), footer.top() - 4.0));
        let mut header_play=None;
        let play = ui
            .scope_builder(egui::UiBuilder::new().max_rect(middle), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("tvbox_details_middle")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let background=ui.painter().add(egui::Shape::Noop);
                        let card=egui::Frame::new().inner_margin(20).show(ui,|ui|{
                        ui.set_min_width(ui.available_width());
                        ui.visuals_mut().override_text_color=Some(egui::Color32::WHITE);
                        ui.with_layout(if ui.available_width()<420.0{egui::Layout::top_down(egui::Align::Min)}else{egui::Layout::left_to_right(egui::Align::Min)},|ui| {
                            let poster_width = (ui.available_width() * 0.20).clamp(110.0, 160.0);
                            let poster_height = poster_width * 1.5;
                            let (bounds, _) = ui.allocate_exact_size(
                                egui::vec2(poster_width, poster_height),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(bounds, 8, ui.visuals().faint_bg_color);
                            if let Some(texture) =
                                self.posters.get(ui.ctx(), &movie.vod_pic).cloned()
                            {
                                egui::Image::new((texture.id(), texture.size_vec2()))
                                    .uv(poster_uv(texture.size_vec2(), bounds.size()))
                                    .corner_radius(8)
                                    .paint_at(ui, bounds);
                            } else {
                                poster_placeholder(ui, bounds);
                            }
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), poster_height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.heading(egui::RichText::new(&movie.vod_name).size(24.0));
                                    ui.add_space(4.0);
                                    let source = self
                                        .sites
                                        .iter()
                                        .find(|site| site.key == site_key)
                                        .map(|site| site.name.as_str())
                                        .unwrap_or(site_key);
                                    ui.label(format!("{}：{}", tr("来源"), source));
                                    ui.horizontal_wrapped(|ui| {
                                        for (label, value) in [
                                            ("年份", &movie.vod_year),
                                            ("地区", &movie.vod_area),
                                            ("类型", &movie.type_name),
                                        ] {
                                            if !value.is_empty() {
                                                ui.label(format!("{}：{}", tr(label), value));
                                            }
                                        }
                                    });
                                    for (label, value) in
                                        [("演员", &movie.vod_actor), ("导演", &movie.vod_director)]
                                    {
                                        if !value.is_empty() {
                                            let text = format!(
                                                "{}：{}",
                                                tr(label),
                                                clean_source_text(value)
                                            );
                                            ui.add(egui::Label::new(&text).truncate())
                                                .on_hover_text(text);
                                        }
                                    }
                                    if !movie.vod_remarks.is_empty() {
                                        ui.weak(&movie.vod_remarks);
                                    }
                                    description_ui(ui,&clean_source_text(&movie.vod_content),&mut self.description_expanded);
                                    ui.add_space(10.0);
                                    ui.add_enabled_ui(!busy,|ui|ui.horizontal_wrapped(|ui|{
                                        if let Some((line,episode))=episodes::resume_selection(movie,&preferences){
                                            let watched=preferences.lock().unwrap_or_else(|e|e.into_inner()).watched;
                                            let name=episodes::lines(movie)[line].1[episode].0.clone();
                                            let label=if watched{tr("续播 {0}").replace("{0}",&name)}else{tr("播放").to_owned()};
                                            if detail_action(ui,&label,DetailAction::Play).clicked(){header_play=Some((line,episode));}
                                        }
                                        let favorite = self
                                            .doc
                                            .favorites
                                            .iter()
                                            .any(|v| v.site == site_key && v.movie.vod_id == movie.vod_id);
                                        if detail_action(ui,tr(if favorite{"已收藏"}else{"收藏"}),DetailAction::Favorite(favorite)).on_hover_text(tr(if favorite{"取消收藏"}else{"收藏影片"})).clicked()
                                        {
                                            self.doc
                                                .favorites
                                                .retain(|v| !(v.site == site_key && v.movie.vod_id == movie.vod_id));
                                            if !favorite {
                                                self.doc.favorites.insert(
                                                    0,
                                                    SavedMovie {
                                                        site: site_key.to_owned(),
                                                        site_name: self
                                                            .sites
                                                            .iter()
                                                            .find(|site| site.key == site_key)
                                                            .map(|site| site.name.clone())
                                                            .unwrap_or_default(),
                                                        movie: card_movie(movie),
                                                    },
                                                );
                                                self.doc.favorites.truncate(1000);
                                            }
                                            self.persist(path);
                                        }

                                        if detail_action(ui,tr("换源搜索"),DetailAction::Search).clicked(){
                                            self.search_query(ui.ctx(),path,movie.vod_name.clone());
                                        }
                                    }));
                                },
                            );
                        });
                        });
                        let rect=card.response.rect;
                        let mut shapes=vec![egui::Shape::rect_filled(rect,8,egui::Color32::from_rgb(30,31,39))];
                        if let Some(texture)=self.posters.backdrop(ui.ctx(),&movie.vod_pic){
                            shapes.push(egui::epaint::RectShape::filled(rect,8,egui::Color32::WHITE)
                                .with_texture(texture.id(),poster_uv(texture.size_vec2(),rect.size())).into());
                        }
                        shapes.push(egui::Shape::rect_filled(rect,8,egui::Color32::from_black_alpha(180)));
                        ui.painter().set(background,egui::Shape::Vec(shapes));
                        ui.add_space(12.0);
                        episodes::picker(
                            ui,
                            movie,
                            &preferences,
                            &mut self.detail_line,
                            &mut self.detail_range,
                            busy,
                            true,
                            false,
                        )
                    })
                    .inner
            })
            .inner;
        ui.allocate_rect(bounds, egui::Sense::hover());
        if let Some((line,episode))=header_play.or(play) {self.begin_playback(ui.ctx(),path,site_key,movie,preferences,line,episode);}

    }
}

fn clean_source_text(value: &str) -> String {
    static TAGS: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    TAGS.get_or_init(|| regex::Regex::new(r"<[^>]*>|\[a=[^\]]*\]|\[/a\]").unwrap())
        .replace_all(value, " ")
        .into_owned()
}

fn card_movie(movie: &Movie) -> Movie {
    Movie {
        recommendation: movie.recommendation,
        vod_id: movie.vod_id.clone(),
        vod_name: movie.vod_name.clone(),
        vod_pic: movie.vod_pic.clone(),
        vod_remarks: movie.vod_remarks.clone(),
        vod_play_url: if movie.vod_play_url.contains('#') {
            "#".into()
        } else {
            String::new()
        },
        ..Default::default()
    }
}

fn record_history(doc: &mut Document, played: &SavedMovie) {
    doc.history
        .retain(|entry| !(entry.site == played.site && entry.movie.vod_id == played.movie.vod_id));
    let mut entry = played.clone();
    entry.movie = card_movie(&entry.movie);
    doc.history.insert(0, entry);
    doc.history.truncate(200);
}

fn playback_source(value: &Value, title: String) -> Result<crate::network_video::Source, String> {
    let url = value["url"].as_str().unwrap_or_default();
    let needs_parse = |v: &Value| {
        v.as_bool().unwrap_or(false)
            || v.as_i64()
                .or_else(|| v.as_str().and_then(|v| v.parse().ok()))
                .unwrap_or(0)
                != 0
    };
    if needs_parse(&value["parse"])
        || needs_parse(&value["jx"])
        || crate::network_video::playback_url(Path::new(url)).is_none()
    {
        return Err(tr("该线路需要网页解析，当前暂不支持").into());
    }
    let mut source = crate::network_video::Source::direct(url.into(), PathBuf::from(url), title);
    source.lyrics=value.get("lyric").or_else(||value.get("lrc")).and_then(Value::as_str).filter(|text|!text.trim().is_empty()).map(str::to_owned);
    if let Some(input) = source.video.first_mut().and_then(|f| f.input.as_mut()) {
        let headers = value.get("header").or_else(|| value.get("headers"));
        if let Some(headers) = headers.and_then(Value::as_object) {
            for (key, value) in headers {
                if let Some(value) = value.as_str() {
                    if !key.contains(['\r', '\n', ':']) && !value.contains(['\r', '\n']) {
                        input.headers.push_str(&format!("{key}: {value}\r\n"));
                    }
                }
            }
        }
    }

    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconnect_commits_new_sites_before_homepage_and_survives_stop() {
        let path = std::env::temp_dir().join(format!("utv-reconnect-{}.utv", std::process::id()));
        save(&path, &Document { site: "gone".into(), ..Default::default() }, None).unwrap();
        let mut project = Project::load(&path).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = format!("http://{}/spider/fixture", listener.local_addr().unwrap());
        let site = Site { key: "new".into(), api: api.clone(), enabled: true, ..Default::default() };
        let loaded = subscriptions::Loaded {
            times:HashMap::new(),
            sites: vec![site.clone()], all: vec![site], services: HashMap::new(),
            snapshots: HashMap::new(), status: HashMap::new(), warnings: vec![],
        };
        let state = BrowseState { site: "new".into(), page: 1, ..Default::default() };
        project.accept_subscriptions(&egui::Context::default(), &path, loaded, state);
        assert_eq!(project.selected().unwrap().api, api);
        assert_eq!(project.pending.as_ref().unwrap().kind,"正在加载站点内容…");
        project.stop_loading();
        drop(listener);
        assert!(project.pending.is_none());
        assert_eq!(project.selected().unwrap().api, api);
        assert_eq!(read(&path).unwrap().0.site,"new");
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn legacy_batch_threads_default_and_persist() {
        let mut value=serde_json::to_value(Document::default()).unwrap();
        value.as_object_mut().unwrap().remove("batch_threads");
        let mut doc:Document=serde_json::from_value(value).unwrap();
        assert_eq!(doc.batch_threads,4);
        doc.batch_threads=8;
        assert_eq!(serde_json::from_value::<Document>(serde_json::to_value(doc).unwrap()).unwrap().batch_threads,8);
    }

    #[test]
    fn auto_switch_defaults_on_for_legacy_documents_and_persists_explicit_off(){
        let mut value=serde_json::to_value(Document::default()).unwrap();value.as_object_mut().unwrap().remove("auto_switch_lines");
        let legacy:Document=serde_json::from_value(value).unwrap();assert!(legacy.auto_switch_lines);
        let doc=Document{auto_switch_lines:false,..Default::default()};
        let restored:Document=serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();assert!(!restored.auto_switch_lines);
    }
    #[test]
    fn overlapping_pages_do_not_end_pagination_but_identical_loops_are_bounded(){
        let mut repeats=HashMap::new();
        let page=|id:&str|vec![Movie{vod_id:id.into(),..Default::default()}];
        // Several different old pages can move after a source reorders its list.
        for id in ["old-a","old-b","old-c","old-d"]{assert!(!repeated_catalog_page(&mut repeats,&page(id),false,false));}
        assert!(!repeated_catalog_page(&mut repeats,&page("old-a"),false,false));
        assert!(repeated_catalog_page(&mut repeats,&page("old-a"),false,false));
        assert!(!repeated_catalog_page(&mut repeats,&page("new"),true,false));assert!(repeats.is_empty());
        assert!(!repeated_catalog_page(&mut repeats,&[],false,true));assert!(repeats.is_empty());
    }
    #[test]
    fn end_marker_requires_an_empty_or_declared_terminal_page(){
        assert!(!terminal_catalog_page(&json!({"list":[{"vod_id":"one"}],"pagecount":3}),2));
        assert!(terminal_catalog_page(&json!({"list":[{"vod_id":"one"}],"pagecount":"2"}),2));
        assert!(terminal_catalog_page(&json!({"list":[]}),3));
        assert!(!terminal_catalog_page(&json!({"list":[{"vod_id":"one"}]}),2));
        assert!(!terminal_catalog_page(&json!({"error":"timeout"}),2));
    }
    #[test]
    fn catpaw_home_filter_map_survives_category_response_merge() {
        let home = json!({
            "filters": {
                "2": [{"key":"year","name":"年份","value":[{"n":"2025","v":"2025"}]}],
                "3": [{"key":"area","name":"地区","value":[{"n":"日本","v":"日本"}]}]
            }
        });
        let category = json!({"list":[]});
        let merged = merged_filter_metadata(&category, &home, "2");
        let groups = filter_groups(&merged, "2");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].key, "year");
        assert_eq!(groups[0].options, vec![("2025".into(), "2025".into())]);
        assert!(filter_groups(&merged, "3").iter().any(|group| group.key == "area"));
    }

    #[test]
    fn categories_without_filter_options_have_no_filter_groups() {
        let definitions = json!({"2": [], "3": [{"key":"year","name":"年份","value":[]}]});
        assert!(filter_groups(&definitions, "2").is_empty());
        assert!(filter_groups(&definitions, "3").is_empty());
    }
    #[test]
    fn filter_icon_only_appears_when_filter_options_are_available() {
        assert!(!show_filter_icon(&[]));
        let groups = vec![FilterGroup {
            key: "area".into(),
            name: "地区".into(),
            options: vec![("中国".into(), "中国".into())],
        }];
        assert!(show_filter_icon(&groups));
    }
    #[test]
    fn empty_filter_map_falls_back_to_category_type_extend() {
        let response = json!({
            "filters": {},
            "class": [
                {"type_id":"2","type_name":"电视剧","type_extend":{"class":"喜剧,剧情","area":"内地","year":"2025,2024"}},
                {"type_id":"3","type_name":"综艺","type_extend":"{\"class\":\"选秀\",\"area\":\"内地\"}"}
            ]
        });
        let definitions = filter_metadata(&response, "2").unwrap();
        let groups = filter_groups(&definitions, "2");
        assert_eq!(groups.iter().map(|group| group.key.as_str()).collect::<Vec<_>>(), vec!["class", "area", "year"]);
        assert_eq!(groups[0].options, vec![("喜剧".into(), "喜剧".into()), ("剧情".into(), "剧情".into())]);
        assert_eq!(filter_groups(&definitions, "3").len(), 2);
    }
    #[test]
    fn filter_metadata_combines_formats_without_losing_other_categories() {
        let response = json!({
            "filters":{"2":[{"key":"year","value":[{"n":"新定义","v":"2026"}]}],"3":[]},
            "class":[
                {"type_id":2,"type_extend":{"year":"2025"}},
                {"type_id":"3","filter":"[{\"field\":\"area\",\"options\":[{\"label\":\"日本\",\"value\":\"JP\"}]}]"},
                {"type_id":"4","converUrl":"{\"class\":\"热血\",\"extend_sort\":\"最新,最热\"}","type_extend":{"year":"2026"}}
            ]
        });
        let definitions = filter_metadata(&response, "2").unwrap();
        assert_eq!(filter_groups(&definitions, "2")[0].options, vec![("新定义".into(), "2026".into())]);
        assert_eq!(filter_groups(&definitions, "3")[0].options, vec![("日本".into(), "JP".into())]);
        let fourth = filter_groups(&definitions, "4");
        assert_eq!(fourth.iter().map(|group|group.key.as_str()).collect::<Vec<_>>(), vec!["class","year","extend_sort"]);
        let encoded = json!({"filters":definitions.to_string()});
        assert_eq!(filter_metadata(&encoded, "2"), Some(definitions));
    }
    #[test]
    fn malformed_filter_definitions_do_not_hide_fallback_options() {
        let response=json!({"filters":{"2":[{"key":"year","value":[]}]},"class":[{"type_id":"2","type_extend":{"year":"2025"}}]});
        let definitions=filter_metadata(&response,"2").unwrap();
        assert_eq!(filter_groups(&definitions,"2")[0].options,vec![("2025".into(),"2025".into())]);
        assert!(filter_metadata(&json!({"filters":"invalid","class":[{"type_id":"2","converUrl":"https://example.invalid/"}]}),"2").is_none());
        let single=json!({"filter":{"id":"year","options":["2025"]}});
        assert_eq!(filter_groups(&filter_metadata(&single,"2").unwrap(),"2")[0].key,"year");
    }
    #[test]
    fn site_filter_state_and_cached_metadata_are_isolated(){
        let dir=std::env::temp_dir().join(format!("utv-filter-site-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();let path=dir.join("test.utv");
        save(&path,&Document{site:"apple".into(),..Default::default()},None).unwrap();
        let mut project=Project::load(&path).unwrap();
        project.category="4".into();project.shown=project.state();
        project.list=vec![Movie{vod_id:"one".into(),vod_name:"One".into(),..Default::default()}];
        project.filter_definitions=json!({"4":[{"key":"year","value":["2025"]}]});
        project.extend.insert("year".into(),"2025".into());project.shown=project.state();
        project.filter_panel_open=true;
        let apple=project.catalog_snapshot().unwrap();
        let gulu=BrowseState{site:"gulu".into(),category:"4".into(),..Default::default()};
        project.apply_state(&gulu);
        assert!(project.filter_definitions.is_null());assert!(!project.filter_panel_open);assert!(project.extend.is_empty());
        // Even a stale same-site definition must be cleared by an empty home.
        project.filter_definitions=apple.filter_definitions.clone();project.filter_panel_open=true;
        project.commit_content(&json!({"class":[{"type_id":"4","type_name":"动漫"}],"filters":{},"list":[]}),&path).unwrap();
        assert!(project.filter_definitions.is_null());assert!(!show_filter_icon(&filter_groups(&project.filter_definitions,"4")));
        assert!(!project.filter_panel_open);
        project.restore_catalog(apple.clone());
        assert_eq!(filter_groups(&project.filter_definitions,"4")[0].key,"year");
        assert_eq!(project.extend.get("year").map(String::as_str),Some("2025"));
        project.apply_state(&gulu);project.shown=gulu;
        let mut legacy=apple;legacy.filter_definitions=Value::Null;
        project.restore_catalog(legacy);
        assert!(project.filter_definitions.is_null());assert!(project.extend.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn cached_refresh_preserves_later_pages_and_manual_stop_restores_previous_view() {
        let directory = std::env::temp_dir().join(format!(
            "utvbox-refresh-stop-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("test.utvbox");
        save(
            &path,
            &Document {
                source: "https://source.example/js.md5".into(),
                site: "a".into(),
                category: "tv".into(),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let mut project = Project::load(&path).unwrap();
        project.category = "tv".into();
        project.shown = project.state();
        project.catalog_cache = catalog_cache::Store::test(directory.join("cache"));
        project.catalog_pages = std::collections::BTreeMap::from([
            (
                1,
                vec![Movie {
                    vod_id: "old".into(),
                    ..Default::default()
                }],
            ),
            (
                2,
                vec![Movie {
                    vod_id: "tail".into(),
                    ..Default::default()
                }],
            ),
        ]);
        project.list = project.catalog_pages.values().flatten().cloned().collect();
        project.refreshing_cache = true;
        project
            .commit_content(
                &json!({"list":[{"vod_id":"fresh","vod_name":"Fresh"}],"page":1,"pagecount":2}),
                &path,
            )
            .unwrap();
        assert_eq!(
            project
                .list
                .iter()
                .map(|movie| movie.vod_id.as_str())
                .collect::<Vec<_>>(),
            ["fresh", "tail"]
        );
        assert_eq!(project.page, 2);
        assert_eq!(project.pages,3,"Refreshing page one must keep a probe after cached page two");
        project.catalog_scroll = 240.0;
        let original = project.catalog_snapshot().unwrap();
        project.doc.site = "b".into();
        project.category = "movie".into();
        project.list.clear();
        project.navigation_return = Some(original);
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        project.pending = Some(Pending {
            rx: receiver,
            cancel: cancel.clone(),
            deadline: None,
            kind: "正在加载站点内容…",
            started: std::time::Instant::now(),
        });
        project.stop_loading();
        assert!(cancel.load(Ordering::Relaxed));
        assert!(project.pending.is_none());
        assert_eq!(project.doc.site, "a");
        assert_eq!(project.category, "tv");
        assert_eq!(project.catalog_scroll, 240.0);
        assert_eq!(project.list.len(), 2);
        assert!(
            sender
                .send(Ok(Event::Content(json!({"list":[]}), project.state())))
                .is_err()
        );
        assert_eq!(directory.parent(), Some(std::env::temp_dir().as_path()));
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn clearing_retained_global_search_keeps_current_site_catalog_and_pending_load(){
        let directory=std::env::temp_dir().join(format!("utvbox-clear-global-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&directory).unwrap();let path=directory.join("test.utvbox");
        save(&path,&Document{site:"current-cat".into(),..Default::default()},None).unwrap();
        let mut project=Project::load(&path).unwrap();project.category="comic".into();project.page=3;project.shown=project.state();
        project.classes=vec![("comic".into(),"漫剧".into())];project.list=vec![Movie{vod_id:"current".into(),..Default::default()}];project.catalog_scroll=350.0;
        project.search_return=Some(BrowseState{site:"old-orange".into(),..Default::default()});
        project.doc.last_browse=project.search_return.clone();project.search_input="Old query".into();project.aggregate.active=true;
        let (tx,rx)=mpsc::channel();let cancel=Arc::new(AtomicBool::new(false));
        project.pending=Some(Pending{rx,cancel:cancel.clone(),deadline:None,kind:"正在加载站点内容…",started:std::time::Instant::now()});
        project.clear_current_search(&egui::Context::default(),&path);
        assert_eq!(project.doc.site,"current-cat");assert_eq!(project.category,"comic");assert_eq!(project.page,3);
        assert_eq!(project.classes[0].0,"comic");assert_eq!(project.list[0].vod_id,"current");assert_eq!(project.catalog_scroll,350.0);
        assert!(project.pending.is_some());assert!(!cancel.load(Ordering::Relaxed));assert!(!project.aggregate.active);assert!(project.search_input.is_empty());
        drop(tx);drop(project);fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn recommendation_search_returns_to_the_original_catalog() {
        let directory = std::env::temp_dir().join(format!(
            "utvbox-search-back-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("test.utvbox");
        save(
            &path,
            &Document {
                site: "preferred".into(),
                category: "series".into(),
                page: 3,
                query: "Previous search".into(),
                search: true,
                search_history: vec!["Previous search".into()],
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let mut project = Project::load(&path).unwrap();
        assert!(project.category.is_empty());
        assert_eq!(project.page, 1);
        assert!(project.query.is_empty());
        assert!(!project.search);
        assert_eq!(project.doc.search_history, vec!["Previous search"]);
        project.category = "series".into();
        project.page = 3;
        project.shown = project.state();
        project.list = vec![Movie {
            vod_id: "original".into(),
            vod_name: "Original".into(),
            ..Default::default()
        }];
        project.catalog_revision = 42;
        let ctx = egui::Context::default();
        project.open_movie(
            &ctx,
            &path,
            "demo",
            Movie {
                recommendation: true,
                vod_id: "douban-id".into(),
                vod_name: "Recommended title".into(),
                ..Default::default()
            },
        );
        assert_eq!(project.query, "Recommended title");
        project.aggregate.active=true;project.aggregate.query=project.query.clone();
        assert_eq!(project.search_input,"Recommended title");assert_eq!(project.section,5);
        project.select_section(0);assert_eq!(project.section,0);assert!(project.aggregate.active);assert_eq!(project.category,"series");
        project.select_section(5);assert_eq!(project.query,"Recommended title");assert!(project.aggregate.active);
        assert!(project.pending.is_none());
        project.aggregate.active = true;
        project.search = true;
        project.clear_current_search(&ctx, &path);
        assert!(project.query.is_empty());assert!(project.search_input.is_empty());assert_eq!(project.section,5);assert!(!project.aggregate.active);
        assert!(project.doc.search_history.contains(&"Previous search".to_owned()));
        assert!(!project.aggregate.active);
        assert!(!project.search);
        assert_eq!(project.doc.site, "preferred");
        assert_eq!(project.category, "series");
        assert_eq!(project.page, 3);
        assert_eq!(project.list[0].vod_id, "original");
        assert_eq!(project.catalog_revision, 42);
        let (restored, _) = read(&path).unwrap();
        assert!(!restored.search);
        assert_eq!(restored.last_browse.unwrap().category, "series");
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn preferences_roundtrip_are_isolated_by_site_and_series() {
        let mut doc = Document::default();
        let a = episodes::key("site-a", "series-1");
        let b = episodes::key("site-a", "series-2");
        let c = episodes::key("site-b", "series-1");
        for (key, intro) in [(&a, 10.0), (&b, 20.0), (&c, 30.0)] {
            doc.episodes.insert(
                key.clone(),
                Arc::new(std::sync::Mutex::new(episodes::Preferences {
                    enabled: true,
                    intro,
                    outro: 15.0,
                    ..Default::default()
                })),
            );
        }
        let restored: Document =
            serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert_eq!(restored.episodes[&a].lock().unwrap().intro, 10.0);
        assert_eq!(restored.episodes[&b].lock().unwrap().intro, 20.0);
        assert_eq!(restored.episodes[&c].lock().unwrap().intro, 30.0);
        restored.episodes[&a].lock().unwrap().intro = 40.0;
        assert_eq!(restored.episodes[&b].lock().unwrap().intro, 20.0);
    }
    #[test]
    fn deleted_history_stays_deleted_after_settings_save_and_reopen_and_failure_keeps_card(){
        let dir=std::env::temp_dir().join(format!("utv-history-delete-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();let path=dir.join("history.utv");let mut doc=Document::default();
        for (site,id) in [("a","one"),("a","two"),("b","one")] {record_history(&mut doc,&SavedMovie{site:site.into(),site_name:site.into(),movie:Movie{vod_id:id.into(),..Default::default()}});}
        doc.favorites=doc.history.clone();save(&path,&doc,None).unwrap();
        let mut project=Project::load(&path).unwrap();assert!(project.remove_library_entry(&path,"a","one",false));
        project.doc.episodes.insert(episodes::key("a","one"),Arc::new(std::sync::Mutex::new(episodes::Preferences{watched:true,watched_position:123.0,..Default::default()})));project.persist(&path);
        let reopened=Project::load(&path).unwrap();assert_eq!(reopened.doc.history.len(),2);assert_eq!(reopened.doc.favorites.len(),3);
        assert!(!reopened.doc.history.iter().any(|e|e.site=="a"&&e.movie.vod_id=="one"));
        let (_,disk)=read(&path).unwrap();let mut external=reopened.doc.clone();external.title="external change".into();save(&path,&external,Some(&disk)).unwrap();
        assert!(!project.remove_library_entry(&path,"a","two",false));assert_eq!(project.doc.history.len(),2);assert!(!project.error.is_empty());
        assert_eq!(read(&path).unwrap().0.history.len(),2);fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn replay_moves_only_the_matching_site_history_to_front() {
        let entry = |site: &str, id: &str| SavedMovie {
            site: site.into(),
            site_name: format!("Name {site}"),
            movie: Movie {
                vod_id: id.into(),
                ..Default::default()
            },
        };
        let mut doc = Document::default();
        record_history(&mut doc, &entry("a", "1"));
        record_history(&mut doc, &entry("b", "1"));
        record_history(&mut doc, &entry("a", "2"));
        record_history(&mut doc, &entry("a", "1"));
        assert_eq!(doc.history.len(), 3);
        assert_eq!(doc.history[0].site, "a");
        assert_eq!(doc.history[0].movie.vod_id, "1");
        assert_eq!(doc.history[1].movie.vod_id, "2");
        assert_eq!(doc.history[2].site, "b");
    }
    #[test]
    fn poster_crop_preserves_scale_and_centers_image() {
        let portrait = poster_uv(egui::vec2(400.0, 600.0), egui::vec2(200.0, 300.0));
        assert_eq!(
            portrait,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0))
        );
        for image in [egui::vec2(800.0, 400.0), egui::vec2(200.0, 900.0)] {
            let bounds = egui::vec2(200.0, 300.0);
            let uv = poster_uv(image, bounds);
            assert_eq!(uv.center(), egui::pos2(0.5, 0.5));
            let visible = image * uv.size();
            assert!((visible.x / visible.y - bounds.x / bounds.y).abs() < 0.0001);
            assert!(uv.min.x >= 0.0 && uv.min.y >= 0.0 && uv.max.x <= 1.0 && uv.max.y <= 1.0);
        }
    }
    #[test]
    fn category_only_reply_after_site_change_cannot_keep_previous_site_metadata(){
        let directory=std::env::temp_dir().join(format!("utvbox-site-metadata-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&directory).unwrap();let path=directory.join("test.utvbox");
        save(&path,&Document{site:"apple".into(),..Default::default()},None).unwrap();
        let mut project=Project::load(&path).unwrap();
        project.commit_content(&json!({"class":[{"type_id":"comic","type_name":"漫剧"},{"type_id":"4k","type_name":"4K专区"}],"filters":{"comic":[]},"list":[]}),&path).unwrap();
        let mut target=project.state();target.site="orange".into();target.category="comic".into();
        project.apply_state(&target);
        project.commit_content(&json!({"list":[{"vod_id":"orange-1","vod_name":"Orange movie"}]}),&path).unwrap();
        assert!(project.classes.is_empty(),"Category-only responses must never inherit another site's class bar");
        assert!(project.filter_definitions.is_null());assert_eq!(project.shown.site,"orange");
        project.commit_content(&json!({"class":[{"type_id":"26","type_name":"漫剧"}],"list":[]}),&path).unwrap();
        project.commit_content(&json!({"list":[{"vod_id":"orange-2","vod_name":"Orange movie"}]}),&path).unwrap();
        assert_eq!(project.classes,vec![("26".into(),"漫剧".into())]);
        let snapshot=project.catalog_snapshot().unwrap();
        project.filter_definitions=json!({"26":[{"key":"year","name":"Year","value":[]}]});
        project.restore_catalog(snapshot);
        assert!(project.filter_definitions.is_null(),"A cache without filters must replace the current definitions too");
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn failed_update_retains_content_and_committed_selection() {
        let directory = std::env::temp_dir().join(format!(
            "utvbox-retain-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("test.utvbox");
        let doc = Document {
            site: "original".into(),
            category: "movie".into(),
            page: 2,
            ..Default::default()
        };
        save(&path, &doc, None).unwrap();
        let mut project = Project::load(&path).unwrap();
        project.category = "movie".into();
        project.page = 2;
        project.shown = project.state();
        project.list = vec![Movie {
            vod_id: "old".into(),
            vod_name: "Original movie".into(),
            ..Default::default()
        }];
        project.classes = vec![("movie".into(), "Movies".into())];
        project.doc.site = "candidate".into();
        project.category = "series".into();
        project.page = 4;
        project.update_failed("request failed".into());
        assert_eq!(project.doc.site, "original");
        assert_eq!(project.category, "movie");
        assert_eq!(project.page, 2);
        assert_eq!(project.list[0].vod_id, "old");
        assert_eq!(project.classes[0].0, "movie");
        assert_eq!(project.notice, "更新失败");
        assert!(project.error.is_empty());
        assert!(
            project
                .commit_content(&json!({"list":[false]}), &path)
                .is_err()
        );
        assert_eq!(project.list[0].vod_id, "old");
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn reject_android_and_external_spider_routes() {
        assert!(
            sites(
                &json!({"sites":[{"api":"csp_Android"}]}),
                "http://127.0.0.1:1234"
            )
            .is_err()
        );
        assert!(
            sites(
                &json!({"video":{"sites":[{"api":"https://remote.invalid/spider/a/3"}]}}),
                "http://127.0.0.1:1234"
            )
            .is_err()
        );
        let config = json!({"video":{"sites":[{"key":"a","api":"/spider/a/3"},{"key":"off","api":"/spider/off/3","enable":false}]}});
        let parsed = sites(&config, "http://127.0.0.1:1234").unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].api, "http://127.0.0.1:1234/spider/a/3");
    }
    #[test]
    fn nullable_metadata_and_numeric_ids() {
        let list = movies(&json!({"list":[{"vod_id":123,"vod_name":"Movie","vod_remarks":null}]}))
            .unwrap();
        assert_eq!(list[0].vod_id, "123");
        assert!(list[0].vod_remarks.is_empty());
    }
    #[test]
    fn follow_site_home_falls_back_only_for_empty_or_failed_content_and_keeps_categories(){
        let make=|key:&str,api:&str|Site{key:key.into(),name:key.into(),api:api.into(),ext:Value::Null,searchable:true,filterable:false,retained:false,enabled:true,subscription:String::new(),source_url:String::new(),lease:None,kind:SiteKind::Cms,parsing:Value::Null};
        let sites=vec![make("play","https://example.invalid/api"),make("douban","http://127.0.0.1/spider/douban/3")];let mut calls=Vec::new();
        let value=homepage_with(&sites[0],&sites,"@current",|site,_|{calls.push(site.key.clone());Ok(if site.key=="play"{json!({"class":[{"type_id":"1","type_name":"Movie"}],"list":[{"vod_id":"config-center"}]})}else{json!({"list":[{"vod_id":"d1","vod_name":"Recommended","_utvbox_recommendation":true}]})})},true).unwrap();
        assert_eq!(calls,vec!["play","douban"]);assert_eq!(value["class"][0]["type_id"],"1");assert_eq!(value["list"][0]["_utvbox_feed_site"],"douban");
        calls.clear();let value=homepage_with(&sites[0],&sites,"@current",|site,_|{calls.push(site.key.clone());Ok(json!({"list":[{"vod_id":"native"}]}))},true).unwrap();assert_eq!(calls,vec!["play"]);assert_eq!(value["list"][0]["vod_id"],"native");
        let value=homepage_with(&sites[0],&sites,"@current",|site,_|if site.key=="play"{Err("home failed".into())}else{Ok(json!({"list":[{"vod_id":"fallback"}]}))},true).unwrap();assert!(home_has_movies(&value));
        let result=homepage_with(&sites[0],&sites[..1],"@current",|_,_|Err("home failed".into()),true);assert_eq!(result.unwrap_err(),"home failed");
    }
    #[test]
    fn recommendation_source_is_independent_and_roundtrips_with_safe_missing_source_fallback(){
        let make=|key:&str,api:&str|Site{key:key.into(),name:key.into(),api:api.into(),ext:Value::Null,searchable:true,filterable:false,retained:false,enabled:true,subscription:String::new(),source_url:String::new(),lease:None,kind:SiteKind::Cms,parsing:Value::Null};
        let sites=vec![make("play","https://example.invalid/api"),make("douban","http://127.0.0.1/spider/douban/3"),make("other","https://example.invalid/other")];
        assert_eq!(recommendation_source(&sites,"play","").unwrap().key,"douban");
        assert_eq!(recommendation_source(&sites,"play","@current").unwrap().key,"play");
        assert_eq!(recommendation_source(&sites,"play","other").unwrap().key,"other");
        assert_eq!(recommendation_source(&sites,"play","removed").unwrap().key,"play");
        let mut doc=Document::default();doc.site="play".into();doc.recommendation_source="other".into();let restored:Document=serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();assert_eq!(restored.site,"play");assert_eq!(restored.recommendation_source,"other");
    }
    #[test]
    fn independent_detail_tab_preserves_catalog_search_and_survives_guoke_playback(){
        let dir=std::env::temp_dir().join(format!("utv-detail-tab-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();let path=dir.join("test.utv");let mut doc=Document::default();doc.site="browse-site".into();save(&path,&doc,None).unwrap();
        let mut project=Project::load(&path).unwrap();assert!(project.detail_tab.is_none());
        project.category="series".into();project.page=3;project.list=vec![Movie{vod_id:"catalog-item".into(),..Default::default()}];project.shown=project.state();project.catalog_scroll=180.0;
        project.set_detail_tab("source-a".into(),Movie{vod_id:"first".into(),vod_name:"First film".into(),..Default::default()});assert_eq!(project.section,6);
        project.select_section(0);assert_eq!(project.category,"series");assert_eq!(project.page,3);assert_eq!(project.doc.site,"browse-site");assert_eq!(project.list[0].vod_id,"catalog-item");assert_eq!(project.catalog_scroll,180.0);
        project.search_input="search term".into();project.aggregate.active=true;project.aggregate.query="search term".into();project.select_section(5);
        project.set_detail_tab("source-b".into(),Movie{vod_id:"second".into(),vod_name:"Second film".into(),..Default::default()});project.select_section(5);
        assert!(project.aggregate.active);assert_eq!(project.search_input,"search term");assert_eq!(project.aggregate.query,"search term");assert_eq!(project.detail_tab.as_ref().unwrap().0,"source-b");
        project.select_section(1);let ctx=egui::Context::default();project.resume_library_movie(&ctx,&path,"history-source",Movie{vod_id:"history".into(),..Default::default()});
        assert_eq!(project.section,2);assert_eq!(project.detail_tab.as_ref().unwrap().1.vod_id,"second");assert_eq!(project.doc.site,"browse-site");
        assert!(Project::load(&path).unwrap().detail_tab.is_none());fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn guoke_reuses_existing_series_tab_without_a_play_request_and_missing_tabs_stay_unhandled(){
        let ctx=egui::Context::default();let project=Path::new("library.utv");
        let key=episodes::tab_key(project,&episodes::key("a","series"));
        ctx.data_mut(|data|data.insert_temp(egui::Id::new("tvbox_open_playback_tabs"),vec![key.clone()]));
        assert!(activate_library_tab(&ctx,project,"a","series"));
        assert_eq!(ctx.data_mut(|data|data.remove_temp::<PathBuf>(egui::Id::new("tvbox_activate_playback_tab"))),Some(key));
        assert!(ctx.data(|data|data.get_temp::<Playback>(egui::Id::new("tvbox_play"))).is_none());
        assert!(!activate_library_tab(&ctx,project,"b","series"));assert!(!activate_library_tab(&ctx,Path::new("other.utv"),"a","series"));
        assert!(ctx.data(|data|data.get_temp::<PathBuf>(egui::Id::new("tvbox_activate_playback_tab"))).is_none());
    }
    #[test]
    fn guoke_retains_its_subtab_and_restores_browsing_without_changing_saved_items(){
        let dir=std::env::temp_dir().join(format!("utv-guoke-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();let path=dir.join("test.utv");
        let mut doc=Document::default();doc.category="series".into();doc.page=4;
        let saved=SavedMovie{site:"demo".into(),site_name:"Demo".into(),movie:Movie{vod_id:"one".into(),..Default::default()}};
        doc.favorites.push(saved.clone());doc.history.push(saved.clone());doc.history.push(saved);
        save(&path,&doc,None).unwrap();let mut project=Project::load(&path).unwrap();
        project.category="series".into();project.page=4;project.shown=project.state();
        project.select_section(1);assert_eq!(project.section,2);assert_eq!(project.item_count(false),2);
        project.section=1;project.library_section=1;project.doc.library_section=1;project.persist(&path);assert_eq!(project.item_count(false),1);
        let reopened=Project::load(&path).unwrap();assert_eq!(reopened.library_section,1);
        project.select_section(3);assert!(project.editing);project.select_section(1);assert_eq!(project.section,1);
        project.select_section(0);assert_eq!(project.category,"series");assert_eq!(project.page,4);
        assert_eq!(project.doc.favorites.len(),1);assert_eq!(project.doc.history.len(),2);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn film_project_extensions_accept_new_legacy_and_uppercase_names(){
        for name in ["film.utv","film.UTV","film.utvbox","film.UTVBOX"]{assert!(is_project(Path::new(name)));}
        for name in ["film.utv.bak","film.utvbox.json","film.mp4"]{assert!(!is_project(Path::new(name)));}
    }
    #[test]
    fn project_save_refuses_overwrite_and_external_edits() {
        let dir = std::env::temp_dir().join(format!(
            "utvbox-document-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        for extension in ["utv", "utvbox"] {
            let path = dir.join(format!("test.{extension}"));
            assert!(is_project(&path));
            let doc = Document::default();
            let disk = save(&path, &doc, None).unwrap();
            assert!(save(&path, &doc, None).is_err());
            let mut changed = doc.clone();
            changed.source = "https://example.invalid/index.js.md5".into();
            let disk = save(&path, &changed, Some(&disk)).unwrap();
            assert_eq!(read(&path).unwrap().0.source, changed.source);
            fs::write(&path, b"external edit").unwrap();
            assert!(save(&path, &doc, Some(&disk)).is_err());
            assert_eq!(fs::read(&path).unwrap(), b"external edit");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
