//! Tab-owned .utvbox projects. Only CatPaw Node subscriptions are executed.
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
mod episodes;
mod runtime;
mod search;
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

pub fn is_project(path: &Path) -> bool {
    path.extension()
        .is_some_and(|v| v.eq_ignore_ascii_case("utvbox"))
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: String,
    schema_version: u32,
    title: String,
    source: String,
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
    #[serde(default)]
    last_browse: Option<BrowseState>,
    #[serde(default)]
    favorites: Vec<SavedMovie>,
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
            resolved: String::new(),
            site: String::new(),
            category: String::new(),
            page: 1,
            query: String::new(),
            search: false,
            search_history: Vec::new(),
            last_browse: None,
            favorites: Vec::new(),
            history: Vec::new(),
            episodes: HashMap::new(),
            site_cache: HashMap::new(),
        }
    }
}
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
#[derive(Clone, Default)]
struct Site {
    key: String,
    name: String,
    api: String,
    ext: Value,
    searchable: bool,
    retained: bool,
}
fn sites(config: &Value, base: &str) -> Result<Vec<Site>, String> {
    let items = config
        .pointer("/video/sites")
        .and_then(Value::as_array)
        .ok_or("JS 服务未返回站点配置")?;
    let base = reqwest::Url::parse(base).map_err(|e| e.to_string())?;
    let mut output = Vec::new();
    for item in items.iter().take(2000) {
        if item["enable"] == false || item["enable"] == 0 {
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
            retained: false,
        });
    }
    if output.is_empty() {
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
        .set_file_name("TvBox.utvbox")
        .add_filter("UTVBox", &["utvbox"])
        .save_file()?;
    path.set_extension("utvbox");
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
    Started(runtime::Service, Vec<Site>, Value, BrowseState, String),
    Content(Value, BrowseState),
    More(Value, BrowseState),
    Detail(Value),
    Play(Value, String, EpisodePlayer),
    Installed,
}
#[derive(Clone, Serialize, Deserialize)]
struct BrowseState {
    site: String,
    category: String,
    page: u32,
    query: String,
    search: bool,
}
fn same_catalog(a: &BrowseState, b: &BrowseState) -> bool {
    a.site == b.site
        && a.category == b.category
        && a.search == b.search
        && (!a.search || a.query == b.query)
}
fn movie_key(movie: &Movie) -> String {
    if movie.vod_id.is_empty() {
        movie.vod_name.clone()
    } else {
        movie.vod_id.clone()
    }
}
fn recommendation_site(site: &Site) -> bool {
    reqwest::Url::parse(&site.api).is_ok_and(|url| url.path().starts_with("/spider/douban/"))
}
fn homepage(
    site: &Site,
    sites: &[Site],
    state: &BrowseState,
    initialize: bool,
) -> Result<Value, String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut value = fetch_content_until(site, state, true, initialize, deadline)?;
    if let Some(recommendations) = sites
        .iter()
        .find(|entry| !entry.retained && recommendation_site(entry))
    {
        if recommendations.key != site.key {
            if let Ok(feed) = fetch_content_until(recommendations, state, true, true, deadline) {
                if feed["list"].as_array().is_some_and(|list| !list.is_empty()) {
                    value["list"] = feed["list"].clone();
                }
            }
        }
    }
    if let Some(list) = value["list"].as_array_mut() {
        list.retain(|movie| movie["vod_id"] != "config-center" && movie["vod_name"] != "扫码配置");
    }
    value["pagecount"] = json!(1);
    Ok(value)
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
        runtime::initialize_timeout(&site.api, &site.ext, remaining()?)?;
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
            json!({"id":state.category,"tid":state.category,"page":state.page.to_string(),"pg":state.page.to_string(),"filter":false,"filters":{},"extend":{}}),
        )
    };
    let mut value = runtime::request_timeout(&site.api, route, &body, remaining()?)?;
    if home {
        if value["class"].as_array().is_none() {
            value["class"] = json!([]);
        }
        if value["list"].as_array().is_none_or(|v| v.is_empty()) {
            if let Ok(videos) = remaining().and_then(|seconds| {
                runtime::request_timeout(&site.api, "homeVideo", &json!({}), seconds)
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
struct Posters {
    images: HashMap<String, Option<egui::TextureHandle>>,
    usage: HashMap<String, u64>,
    sequence: u64,
    tx: mpsc::Sender<(String, Option<egui::ColorImage>)>,
    rx: mpsc::Receiver<(String, Option<egui::ColorImage>)>,
    active: usize,
}
impl Default for Posters {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            images: HashMap::new(),
            usage: HashMap::new(),
            sequence: 0,
            tx,
            rx,
            active: 0,
        }
    }
}
impl Posters {
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((url, image)) = self.rx.try_recv() {
            self.active = self.active.saturating_sub(1);
            if self.images.contains_key(&url) {
                self.images.insert(
                    url,
                    image.map(|image| {
                        ctx.load_texture("utvbox_poster", image, egui::TextureOptions::LINEAR)
                    }),
                );
            }
        }
    }
    fn prune(&mut self) {
        if self.images.len() > 200 {
            self.images.clear();
            self.usage.clear();
        }
    }
    fn get(&mut self, ctx: &egui::Context, url: &str) -> Option<&egui::TextureHandle> {
        self.sequence = self.sequence.wrapping_add(1);
        if self.images.contains_key(url) {
            self.usage.insert(url.into(), self.sequence);
        }
        if !url.is_empty() && !self.images.contains_key(url) && self.active < 4 {
            if self.images.len() >= 200 {
                if let Some(oldest) = self
                    .usage
                    .iter()
                    .min_by_key(|(_, age)| *age)
                    .map(|(key, _)| key.clone())
                {
                    self.images.remove(&oldest);
                    self.usage.remove(&oldest);
                }
            }
            self.images.insert(url.into(), None);
            self.usage.insert(url.into(), self.sequence);
            self.active += 1;
            let url = url.to_owned();
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let image = runtime::poster(&url).ok();
                let _ = tx.send((url, image));
                ctx.request_repaint();
            });
        }
        self.images.get(url).and_then(Option::as_ref)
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
    source_input: String,
    node: Option<PathBuf>,
    page: u32,
    pages: u32,
    category: String,
    classes: Vec<(String, String)>,
    list: Vec<Movie>,
    detail: Option<Movie>,
    query: String,
    search: bool,
    section: u8,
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
        let (doc, disk) = read(path)?;
        let source_input = doc.source.clone();
        let category = doc.category.clone();
        let page = doc.page.clamp(1, 100000);
        let query = doc.query.clone();
        let search = doc.search;
        let shown = BrowseState {
            site: doc.site.clone(),
            category: category.clone(),
            page,
            query: query.clone(),
            search,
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
            source_input,
            node: runtime::node_path(),
            page,
            pages: 1,
            category,
            classes: Vec::new(),
            list: Vec::new(),
            detail: None,
            query,
            search,
            section: 0,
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
        Some(catalog_cache::Snapshot {
            source: self.doc.source.clone(),
            base: self
                .service
                .as_ref()
                .map(|service| service._inner.base.clone())
                .unwrap_or_default(),
            state: self.shown.clone(),
            classes: self.classes.clone(),
            total_pages: self.pages,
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
        if let Some(service) = &self.service {
            snapshot.rebase(&service._inner.base);
        }
        self.apply_state(&snapshot.state);
        self.shown = snapshot.state.clone();
        self.list = snapshot.list();
        self.classes = snapshot.classes;
        self.pages = snapshot.total_pages;
        self.catalog_pages = snapshot.chunks;
        self.catalog_scroll = snapshot.scroll;
        self.restore_scroll = Some(snapshot.scroll);
        self.detail = None;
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
        } else {
            self.apply_state(&self.shown.clone());
        }
        self.notice = "已停止加载".into();
        self.status_error.clear();
        let path = self.project_path.clone();
        self.persist(&path);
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
            deadline: if kind == "正在检查订阅更新…" {
                Some(std::time::Instant::now() + std::time::Duration::from_secs(60))
            } else {
                None
            },
            kind,
            started: std::time::Instant::now(),
        });
        std::thread::spawn(move || {
            let _ = tx.send(work(cancel));
            ctx.request_repaint();
        });
    }
    fn start(&mut self, ctx: &egui::Context, path: &Path) {
        self.start_source(ctx, path, self.doc.source.clone());
    }
    fn state(&self) -> BrowseState {
        BrowseState {
            site: self.doc.site.clone(),
            category: self.category.clone(),
            page: self.page,
            query: self.query.clone(),
            search: self.search,
        }
    }
    fn apply_state(&mut self, state: &BrowseState) {
        self.doc.site = state.site.clone();
        self.category = state.category.clone();
        self.page = state.page;
        self.query = state.query.clone();
        self.search = state.search;
    }
    fn start_source(&mut self, ctx: &egui::Context, path: &Path, source: String) {
        if source.is_empty() {
            self.editing = true;
            self.section = 3;
            return;
        }
        let Some(node) = self.node.clone() else {
            self.editing = true;
            self.error = tr("请先下载或选择 Node.js 组件").into();
            return;
        };
        let mut state = self.state();
        if source != self.doc.source {
            state.site.clear();
            state.category.clear();
            state.page = 1;
            state.search = false;
            state.query.clear();
        }
        let previous = self
            .doc
            .site_cache
            .get(&source)
            .cloned()
            .unwrap_or_else(|| {
                if source == self.doc.source {
                    self.service
                        .as_ref()
                        .map(|service| stations::snapshot(&self.sites, &service._inner.base))
                        .unwrap_or_default()
                } else {
                    Vec::new()
                }
            });
        let path = path.to_owned();
        let (progress, phases) = mpsc::channel();
        self.job(ctx, "正在检查订阅更新…", move |cancel| {
            let report = |stage: &str| {
                let _ = progress.send(stage.to_owned());
            };
            let service = runtime::Service::start(&source, &path, &node, &cancel, &report)?;
            report("正在读取站点列表…");
            let config = runtime::config(&service)?;
            let fresh = match sites(&config, &service.base) {
                Ok(sites) => sites,
                Err(error) => {
                    if !previous.is_empty()
                        && config.pointer("/video/sites").is_some_and(Value::is_array)
                    {
                        Vec::new()
                    } else {
                        return Err(error);
                    }
                }
            };
            let sites = stations::merge(&previous, fresh, &service.base);
            if sites.is_empty() {
                return Err(tr("没有可用的 CatPaw 站点").into());
            }
            let mut index = sites
                .iter()
                .position(|site| site.key == state.site)
                .unwrap_or_else(|| sites.iter().position(|site| !site.retained).unwrap_or(0));
            if sites[index].key != state.site {
                state.site = sites[index].key.clone();
                state.category.clear();
                state.page = 1;
                state.search = false;
            }
            report("正在加载站点内容…");
            let home = match homepage(&sites[index], &sites, &state, true) {
                Ok(value) => value,
                Err(error) => {
                    if !sites[index].retained {
                        return Err(error);
                    }
                    let Some(fallback) = sites.iter().position(|site| !site.retained) else {
                        return Err(error);
                    };
                    index = fallback;
                    state.site = sites[index].key.clone();
                    state.category.clear();
                    state.page = 1;
                    state.search = false;
                    homepage(&sites[index], &sites, &state, true)?
                }
            };
            let selected = &sites[index];
            let value = if !state.category.is_empty() && !state.search {
                let mut value = fetch_content(selected, &state, false, false)?;
                value["class"] = home["class"].clone();
                for field in ["hot_search", "hotSearch", "search_hot", "hot"] {
                    if let Some(hot) = home.get(field) {
                        value[field] = hot.clone();
                    }
                }
                value
            } else {
                home
            };
            Ok(Event::Started(service, sites, value, state, source))
        });
        self.progress = Some(phases);
    }
    fn selected(&self) -> Option<Site> {
        self.sites.iter().find(|s| s.key == self.doc.site).cloned()
    }
    fn content(&mut self, ctx: &egui::Context, home: bool) {
        self.more = None;
        let Some(site) = self.selected() else {
            return;
        };
        let mut state = self.state();
        let previous = self.catalog_snapshot();
        self.remember_catalog();
        let cached = self.catalog_cache.get(&self.doc.source, &state);
        let hit = cached.is_some();
        if let Some(snapshot) = cached {
            state.page = snapshot.chunks.keys().next().copied().unwrap_or(1);
            self.restore_catalog(snapshot);
        } else {
            self.apply_state(&self.shown.clone());
            self.query = state.query.clone();
        }
        let initialize = !self.initialized.contains(&site.key);
        let sites = self.sites.clone();
        self.job(ctx, "正在加载站点内容…", move |_cancel| {
            Ok(Event::Content(
                if home {
                    homepage(&site, &sites, &state, initialize)?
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
        self.query = query.clone();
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
    fn exit_search(&mut self, ctx: &egui::Context, path: &Path) {
        self.aggregate.close();
        self.pending = None;
        self.more = None;
        self.detail = None;
        self.section = 0;
        let cached = self.search_return.take();
        let restore = cached
            .clone()
            .or_else(|| self.doc.last_browse.clone())
            .unwrap_or_else(|| BrowseState {
                site: self.doc.site.clone(),
                category: String::new(),
                page: 1,
                query: String::new(),
                search: false,
            });
        self.apply_state(&restore);
        self.search = false;
        self.shown = self.state();
        self.doc.category = self.category.clone();
        self.doc.page = self.page;
        self.doc.search = false;
        self.doc.query = self.query.clone();
        self.persist(path);
        if cached.is_none() {
            self.content(ctx, self.category.is_empty());
        }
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
                .map(|movie| (self.doc.site.clone(), movie.clone())),
        }
    }
    fn open_movie(&mut self, ctx: &egui::Context, path: &Path, movie: Movie) {
        if movie.recommendation || movie.vod_id.starts_with("msearch:") {
            self.search_query(ctx, path, movie.vod_name.clone());
            return;
        }
        let Some(site) = self.selected() else {
            return;
        };
        let initialize = !self.initialized.contains(&site.key);
        self.job(ctx, "正在加载影片详情…", move |_cancel| {
            if initialize {
                runtime::initialize(&site.api, &site.ext)?;
            }
            Ok(Event::Detail(runtime::request(
                &site.api,
                "detail",
                &json!({"id":movie.vod_id,"ids":[movie.vod_id]}),
            )?))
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
        self.aggregate.close();
        self.suggestions.update(&self.doc.site, value);
        self.detail = None;
        self.initialized.insert(self.doc.site.clone());
        self.posters.prune();
        if self.refreshing_cache && list.is_empty() && !self.list.is_empty() {
            return Err(tr("站点未返回内容，继续显示缓存").into());
        }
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
                                let page_items = items.clone();
                                let mut known: HashSet<_> =
                                    self.list.iter().map(movie_key).collect();
                                let original = self.list.len();
                                self.list.extend(
                                    items
                                        .into_iter()
                                        .filter(|movie| known.insert(movie_key(movie))),
                                );
                                if self.list.len() == original {
                                    self.pages = self.page;
                                } else {
                                    self.catalog_pages.insert(state.page, page_items);
                                    self.page = state.page;
                                    self.pages = value["pagecount"]
                                        .as_u64()
                                        .or_else(|| {
                                            value["pagecount"].as_str().and_then(|v| v.parse().ok())
                                        })
                                        .unwrap_or(self.page as u64 + 1)
                                        .clamp(self.page as u64, 100000)
                                        as u32;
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
                    .is_some_and(|job| job.kind == "正在检查订阅更新…");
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
            .is_some_and(|job| job.kind == "正在检查订阅更新…");
        self.pending = None;
        self.progress = None;
        self.phase_started = None;
        match event {
            Err(e) => {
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
            Ok(Event::Installed) => {
                self.node = runtime::node_path();
                self.start(ui.ctx(), path);
            }
            Ok(Event::Started(service, sites, value, state, source)) => {
                if service.offline && self.service.is_some() {
                    self.notice = "更新失败".into();
                    self.status_error = tr("订阅更新失败，正在使用上次可用缓存").into();
                    return;
                }
                self.apply_state(&state);
                self.suggestions.reset();
                self.doc.source = source;
                self.doc.resolved = service.resolved.clone();
                self.doc.site_cache.insert(
                    self.doc.source.clone(),
                    stations::snapshot(&sites, &service.base),
                );
                self.notice = if service.offline {
                    "更新失败"
                } else {
                    "订阅已更新"
                }
                .into();
                self.status_error = if service.offline {
                    tr("订阅更新失败，正在使用上次可用缓存").into()
                } else {
                    String::new()
                };
                self.service = Some(ServiceLease {
                    _inner: Arc::new(service),
                });
                self.sites = sites;
                self.initialized.clear();
                if let Err(error) = self.commit_content(&value, path) {
                    self.error = error;
                } else if self.search && !self.query.is_empty() {
                    self.aggregate.start(
                        ui.ctx(),
                        self.query.clone(),
                        &self.sites,
                        &self.doc.site,
                        self.service.clone(),
                    );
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
            Ok(Event::Detail(value)) => match movies(&value) {
                Ok(items) => {
                    self.initialized.insert(self.doc.site.clone());
                    self.detail = items.into_iter().next();
                    self.detail_line = self
                        .detail
                        .as_ref()
                        .and_then(|movie| {
                            self.doc
                                .episodes
                                .get(&episodes::key(&self.doc.site, &movie.vod_id))
                        })
                        .map(|p| p.lock().unwrap_or_else(|e| e.into_inner()).line)
                        .unwrap_or(0);
                    self.detail_range = self
                        .detail
                        .as_ref()
                        .and_then(|movie| {
                            self.doc
                                .episodes
                                .get(&episodes::key(&self.doc.site, &movie.vod_id))
                        })
                        .map(|preferences| {
                            preferences
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .episode
                                / 40
                        })
                        .unwrap_or(0);
                    if self.detail.is_none() {
                        self.error = tr("未找到影片详情").into();
                    }
                }
                Err(e) => self.error = e,
            },
            Ok(Event::More(_, _)) => {}
            Ok(Event::Play(value, title, mut player)) => {
                let source = match playback_source(&value, title) {
                    Ok(source) => source,
                    Err(error) => {
                        self.error = error;
                        return;
                    }
                };
                player.ready(ui.ctx());
                let key = player.tab_key();
                let headers = source.video[0]
                    .input
                    .as_ref()
                    .map(|v| v.headers.clone())
                    .unwrap_or_default();
                ui.ctx().data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("tvbox_play"),
                        Playback {
                            url: source.url,
                            title: source.title,
                            headers,
                            lease: self.service.clone(),
                            key: Some(key),
                            player: Some(Arc::new(std::sync::Mutex::new(player))),
                        },
                    )
                });
            }
        }
    }
    fn show(&mut self, ui: &mut egui::Ui, path: &Path) {
        self.poll(ui, path);
        if self.aggregate.poll() {
            self.query = self.aggregate.query.clone();
            self.search = true;
            self.section = 0;
            self.page = 1;
            self.category.clear();
            self.detail = None;
            self.doc.query = self.query.clone();
            self.doc.search = true;
            self.doc.category.clear();
            self.doc.page = 1;
            self.shown = self.state();
            self.persist(path);
            self.notice = "更新成功".into();
            self.status_error.clear();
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
        if !self.started {
            self.started = true;
            self.start(ui.ctx(), path);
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
                for (index, label) in ["影视", "收藏", "观看历史", "订阅设置"].iter().enumerate()
                {
                    if ui
                        .selectable_label(self.section == index as u8, tr(label))
                        .clicked()
                    {
                        if self.section == 0 && index != 0 {
                            self.browse_return = Some(self.state());
                        }
                        let returning = self.section != 0 && index == 0;
                        self.section = index as u8;
                        self.editing = index == 3;
                        self.detail = None;
                        if returning {
                            self.pending = None;
                            if let Some(state) = self.browse_return.take() {
                                self.apply_state(&state);
                            }
                        }
                    }
                }
                if ui.button(tr("刷新订阅")).clicked() {
                    self.start(ui.ctx(), path);
                }
                if let Some(service) = &self.service {
                    ui.hyperlink_to(tr("源配置中心"), format!("{}/website", service._inner.base));
                }
            });
            let status = if self.pending.is_some() {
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
                let color = if !self.status_error.is_empty() {
                    ui.visuals().error_fg_color
                } else {
                    ui.visuals().weak_text_color()
                };
                ui.colored_label(color, status)
                    .on_hover_text(tr(&self.status_error));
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
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        let search_button = ui.button(tr("搜索"));
                        let clicked = search_button.clicked();
                        let width = (ui.available_width() - 4.0).clamp(70.0, 180.0);
                        let input = ui.add(
                            egui::TextEdit::singleline(&mut self.query)
                                .hint_text(tr("搜索影片"))
                                .desired_width(width),
                        );
                        let popup = ui.id().with("tvbox_search_history");
                        if input.clicked() || input.gained_focus() || input.changed() {
                            ui.memory_mut(|memory| memory.open_popup(popup));
                            if let Some(site) = self.selected() {
                                self.suggestions.ensure(
                                    ui.ctx(),
                                    site,
                                    &self.classes,
                                    self.service.clone(),
                                );
                            }
                        }
                        let mut chosen = None;
                        let mut clear_history = false;
                        let screen = ui.ctx().screen_rect();
                        let suggestion_width = (screen.width() - 24.0).clamp(120.0, 340.0);
                        let mut anchor = input.clone();
                        let left = (search_button.rect.right() - suggestion_width).max(screen.left() + 8.0);
                        anchor.rect = egui::Rect::from_min_size(
                            egui::pos2(left, input.rect.top() + 3.0),
                            egui::vec2(suggestion_width, input.rect.height()),
                        );
                        egui::popup::popup_below_widget(
                            ui,
                            popup,
                            &anchor,
                            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
                            |ui| {
                                let margin = egui::Frame::popup(ui.style()).total_margin().sum().x;
                                ui.set_width((suggestion_width - margin).max(100.0));
                                (chosen, clear_history) = self.suggestions.show(ui, &self.doc.search_history);
                                if chosen.is_some() {
                                    ui.close_menu();
                                }
                            },
                        );
                        if clear_history {
                            self.doc.search_history.clear();
                            self.persist(path);
                            ui.ctx().request_repaint();
                        }
                        if let Some(query) = chosen {
                            self.search_query(ui.ctx(), path, query);
                        } else if clicked
                            || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            ui.memory_mut(|memory| memory.close_popup());
                            self.search_query(ui.ctx(), path, self.query.clone());
                        }
                    });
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
        if self.editing || self.doc.source.is_empty() {
            egui::Frame::group(ui.style())
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.heading(tr("导入影视订阅"));
                    ui.label(tr(
                        "粘贴 JS 订阅或接口导航地址；每次打开工程自动更新，失败使用缓存。",
                    ));
                    ui.add_enabled(
                        !busy,
                        egui::TextEdit::singleline(&mut self.source_input)
                            .hint_text("https://…/index.js.md5")
                            .desired_width(ui.available_width()),
                    );
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr("导入订阅")).clicked() {
                                match reqwest::Url::parse(self.source_input.trim()) {
                                    Ok(url)
                                        if matches!(url.scheme(), "http" | "https")
                                            && url.host_str().is_some() =>
                                    {
                                        self.error.clear();
                                        self.editing = false;
                                        self.section = 0;
                                        self.start_source(ui.ctx(), path, url.to_string());
                                    }
                                    _ => self.error = tr("请输入有效的 HTTP 或 HTTPS 地址").into(),
                                }
                            }
                            if self.node.is_none() && ui.button(tr("下载 Node.js 组件")).clicked()
                            {
                                self.job(ui.ctx(), "正在下载 Node.js…", |_cancel| {
                                    runtime::install_node()?;
                                    Ok(Event::Installed)
                                });
                            }
                            if ui.button(tr("选择 Node.js…")).clicked() {
                                if let Some(node) = rfd::FileDialog::new()
                                    .add_filter("Node.js", &["exe"])
                                    .pick_file()
                                {
                                    match runtime::select_node(&node) {
                                        Ok(()) => {
                                            self.node = Some(node);
                                            self.error.clear();
                                        }
                                        Err(e) => self.error = e,
                                    }
                                }
                            }
                        });
                    });
                    if let Some(node) = &self.node {
                        ui.weak(node.display().to_string());
                    }
                    ui.hyperlink_to(
                        tr("组件来源与许可"),
                        "https://github.com/nodejs/node/blob/main/LICENSE",
                    );
                    if !self.doc.resolved.is_empty() {
                        ui.label(tr("实际订阅"));
                        ui.label(&self.doc.resolved);
                    }
                    ui.weak(tr(
                        "当前支持 CatPaw JS 订阅；安卓 JAR、普通 JS Spider 和网页解析暂不支持。",
                    ));
                });
        }
        if self.section == 3 || self.editing || self.doc.source.is_empty() {
            return;
        }
        if self.sites.is_empty() && self.section == 0 {
            return;
        }
        let aggregate = self.section == 0 && self.aggregate.active;
        if aggregate {
            let height = ui.available_height().max(120.0);
            let mut back = false;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(165.0, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        let (changed, exit) = self.aggregate.sidebar(ui);
                        back |= exit;
                        if changed {
                            self.detail = None;
                        }
                    },
                );
                ui.separator();
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.catalog(ui, path, busy, true),
                );
            });
            if back {
                self.exit_search(ui.ctx(), path);
            }
        } else {
            self.catalog(ui, path, busy, false);
        }
    }
    fn catalog(&mut self, ui: &mut egui::Ui, path: &Path, busy: bool, aggregate: bool) {
        if let Some(movie) = self.detail.clone() {
            self.details(ui, path, &movie, busy);
            return;
        }
        if self.section == 0 && !aggregate {
            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal_wrapped(|ui| {
                    self.site_selector(ui, busy);
                    if ui
                        .selectable_label(!self.search && self.category.is_empty(), tr("主页"))
                        .clicked()
                    {
                        self.category.clear();
                        self.search = false;
                        self.page = 1;
                        self.content(ui.ctx(), true);
                    }
                    let mut chosen = None;
                    for (id, name) in &self.classes {
                        if ui
                            .selectable_label(!self.search && self.category == *id, name)
                            .clicked()
                        {
                            chosen = Some(id.clone());
                        }
                    }
                    if let Some(id) = chosen {
                        self.category = id;
                        self.search = false;
                        self.page = 1;
                        self.content(ui.ctx(), false);
                    }
                });
            });
            ui.add_space(10.0);
        }

        let count = self.item_count(aggregate);
        if count == 0 {
            ui.weak(tr("暂无内容，请选择分类或搜索影片"));
        }
        let available = (ui.available_width() - 18.0).max(48.0);
        let columns = ((available / 148.0).floor() as usize).clamp(1, 12);
        let width = ((available - 8.0 * (columns - 1) as f32) / columns as f32).max(48.0);
        let poster_height = width * 1.5;
        let rows = count.div_ceil(columns);
        let mut clicked = None;
        let mut remove_history = None;
        let mut tail = false;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 14.0);
            let mut scroll = egui::ScrollArea::vertical()
                .id_salt((
                    "tvbox_virtual",
                    catalog_cache::key(&self.doc.source, &self.shown),
                    self.section,
                    aggregate,
                ))
                .max_height((ui.available_height() - 28.0).max(100.0))
                .auto_shrink([false, false]);
            if self.section == 0 && !aggregate {
                if let Some(offset) = self.restore_scroll.take() {
                    scroll = scroll.vertical_scroll_offset(offset);
                }
            }
            let output = scroll.show_rows(ui, poster_height, rows, |ui, range| {
                tail = range.end >= rows;
                egui::Grid::new("tvbox_visible_movies")
                    .num_columns(columns)
                    .spacing([8.0, 14.0])
                    .show(ui, |ui| {
                        for index in range.start * columns..(range.end * columns).min(count) {
                            let Some((site, movie)) = self.item_at(index, aggregate) else {
                                continue;
                            };
                            let (site, movie) = (&site, &movie);
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, poster_height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    let response = ui.add_enabled(
                                        !busy,
                                        egui::Button::new("")
                                            .min_size(egui::vec2(width, poster_height))
                                            .corner_radius(8),
                                    );
                                    let bounds = response.rect;
                                    if ui.is_rect_visible(bounds) {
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
                                    if matches!(self.section, 1 | 2) {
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
                self.catalog_scroll = output.state.offset.y;
            }
        });
        if let Some((site, id)) = remove_history {
            if self.section == 1 {
                self.doc
                    .favorites
                    .retain(|entry| !(entry.site == site && entry.movie.vod_id == id));
                if let Some(preferences) = self.doc.episodes.get(&episodes::key(&site, &id)) {
                    preferences
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .favorite = false;
                }
            } else {
                self.doc
                    .history
                    .retain(|entry| !(entry.site == site && entry.movie.vod_id == id));
            }
            self.persist(path);
        }
        if let Some((site, movie)) = clicked {
            if self.sites.iter().any(|s| s.key == site) {
                self.doc.site = site;
                self.persist(path);
                self.open_movie(ui.ctx(), path, movie);
            } else {
                self.error = tr("该影片的站点已不在当前订阅中").into();
            }
        }

        if tail && count > 0 && self.section == 0 && !busy {
            if aggregate {
                self.aggregate.load_more(ui.ctx(), self.service.clone());
            } else if !self.category.is_empty() || self.search {
                self.load_more(ui.ctx());
            }
        }
        ui.horizontal(|ui| {
            ui.weak(tr("已加载 {0} 部").replace("{0}", &count.to_string()));
            if aggregate {
                if self.aggregate.has_retry() && ui.button(tr("重试加载")).clicked() {
                    self.aggregate.retry();
                }
            } else if self.more_blocked && ui.button(tr("重试加载")).clicked() {
                self.more_blocked = false;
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
            let menu = ui.menu_button(label, |ui| {
                let available = (ui.ctx().screen_rect().width() - 48.0).max(240.0);
                let width = available.min(720.0);
                let columns = if width >= 600.0 { 4 } else { 3 };
                ui.set_width(width);
                ui.horizontal(|ui| {
                    let count = self.sites.iter().filter(|site| {
                        site_match(&site.name, &self.site_filter)
                            .or_else(|| site_match(&site.key, &self.site_filter))
                            .is_some()
                    }).count();
                    ui.label(format!("{} / {}", count, self.sites.len()));
                    let input_width = (ui.available_width() - 16.0).max(80.0);
                    let frame = egui::Frame::new()
                        .fill(ui.visuals().extreme_bg_color)
                        .stroke(egui::Stroke::new(1.0, ui.visuals().text_color().gamma_multiply(0.5)))
                        .corner_radius(4.0)
                        .inner_margin(egui::vec2(6.0, 4.0));
                    let input = frame.show(ui, |ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.site_filter)
                            .hint_text(tr("搜索站点"))
                            .frame(false)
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
                let height = (ui.ctx().screen_rect().height() * 0.55).clamp(120.0, 420.0);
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
                                        ui.close_menu();
                                    }
                                    if (index + 1) % columns == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            });
            let center = egui::pos2(menu.response.rect.right() - 7.0, menu.response.rect.center().y);
            let color = ui.style().interact(&menu.response).fg_stroke.color;
            ui.painter().add(egui::Shape::convex_polygon(
                vec![center + egui::vec2(-3.0, -2.0), center + egui::vec2(3.0, -2.0), center + egui::vec2(0.0, 2.0)],
                color,
                egui::Stroke::NONE,
            ));
        });
        if let Some(site) = selected {
            self.doc.site = site;
            self.category.clear();
            self.search = false;
            self.section = 0;
            self.page = 1;
            self.content(ui.ctx(), true);
        }
    }
    fn details(&mut self, ui: &mut egui::Ui, path: &Path, movie: &Movie, busy: bool) {
        ui.horizontal(|ui| {
            if ui.button(tr("返回列表")).clicked() {
                self.detail = None;
            }
            let favorite = self
                .doc
                .favorites
                .iter()
                .any(|v| v.site == self.doc.site && v.movie.vod_id == movie.vod_id);
            if ui
                .add_enabled(
                    !busy,
                    egui::Button::new(
                        egui::RichText::new(tr(if favorite {
                            "取消收藏"
                        } else {
                            "收藏影片"
                        }))
                        .color(if favorite {
                            egui::Color32::from_rgb(230, 75, 75)
                        } else {
                            egui::Color32::from_rgb(40, 175, 90)
                        }),
                    ),
                )
                .clicked()
            {
                self.doc
                    .favorites
                    .retain(|v| !(v.site == self.doc.site && v.movie.vod_id == movie.vod_id));
                if !favorite {
                    self.doc.favorites.insert(
                        0,
                        SavedMovie {
                            site: self.doc.site.clone(),
                            site_name: self
                                .sites
                                .iter()
                                .find(|site| site.key == self.doc.site)
                                .map(|site| site.name.clone())
                                .unwrap_or_default(),
                            movie: card_movie(movie),
                        },
                    );
                    self.doc.favorites.truncate(1000);
                }
                self.persist(path);
            }
        });
        let pref_key = episodes::key(&self.doc.site, &movie.vod_id);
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
            .any(|entry| entry.site == self.doc.site && entry.movie.vod_id == movie.vod_id);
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
        let play = ui
            .scope_builder(egui::UiBuilder::new().max_rect(middle), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("tvbox_details_middle")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            let poster_width = (ui.available_width() * 0.24).clamp(110.0, 210.0);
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
                                    ui.heading(&movie.vod_name);
                                    let source = self
                                        .sites
                                        .iter()
                                        .find(|site| site.key == self.doc.site)
                                        .map(|site| site.name.as_str())
                                        .unwrap_or(&self.doc.site);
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
                                    ui.label(clean_source_text(&movie.vod_content));
                                    if ui
                                        .add_enabled(!busy, egui::Button::new(tr("快速搜索")))
                                        .clicked()
                                    {
                                        self.search_query(ui.ctx(), path, movie.vod_name.clone());
                                    }
                                },
                            );
                        });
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
        if let Some((line, episode)) = play {
            if let Some(site) = self.selected() {
                let lines = episodes::lines(movie);
                let (flag, entries) = &lines[line];
                let (name, id) = &entries[episode];
                let body = json!({"flag":flag,"id":id,"vipFlags":[]});
                let title = format!("{} · {}", movie.vod_name, name);
                let api = site.api.clone();
                let player =
                    EpisodePlayer::new(path, site, movie.clone(), preferences, line, episode);
                self.job(ui.ctx(), "正在获取播放地址…", move |_cancel| {
                    Ok(Event::Play(
                        runtime::request(&api, "play", &body)?,
                        title,
                        player,
                    ))
                });
            }
        }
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
                &json!({"list":[{"vod_id":"fresh","vod_name":"Fresh"}],"pagecount":9}),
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
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let mut project = Project::load(&path).unwrap();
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
            Movie {
                recommendation: true,
                vod_id: "douban-id".into(),
                vod_name: "Recommended title".into(),
                ..Default::default()
            },
        );
        assert_eq!(project.query, "Recommended title");
        assert!(project.pending.is_none());
        project.aggregate.active = true;
        project.doc.site = "temporary-detail-site".into();
        project.category.clear();
        project.page = 1;
        project.search = true;
        project.exit_search(&ctx, &path);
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
        let path = dir.join("test.utvbox");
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
        fs::remove_dir_all(dir).unwrap();
    }
}
