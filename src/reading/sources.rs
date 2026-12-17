//! Source management only. Imported rules are retained as data, never executed here.
use super::engine;
use crate::localization::tr;
use eframe::egui;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    time::Duration,
};
const LIMIT: u64 = 32 * 1024 * 1024;
type Imported = Result<(Vec<Value>, Option<String>), String>;

fn bytes(reader: impl Read) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    reader
        .take(LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > LIMIT {
        return Err(tr("阅读配置或书源文件过大").into());
    }
    Ok(data)
}
fn website_source(name: &str, raw: &str) -> Result<Value, String> {
    let raw = raw.trim();
    let raw = if raw.contains("://") { raw.to_owned() } else { format!("https://{raw}") };
    let mut url = reqwest::Url::parse(&raw).map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https") || !url.domain().is_some_and(|s| s.contains('.'))
        || !url.username().is_empty() || url.password().is_some() {
        return Err(tr("无效的网址").into());
    }
    let name = if name.trim().is_empty() { url.host_str().unwrap_or_default() } else { name.trim() }.to_owned();
    Ok(json!({"bookSourceName":name,"bookSourceUrl":url.as_str(),"bookSourceType":0,"enabled":true,"autoDiscover":true}))
}
fn parse(data: &[u8]) -> Result<Vec<Value>, String> {
    let value: Value = serde_json::from_slice(data.strip_prefix(&[239, 187, 191]).unwrap_or(data))
        .map_err(|e| e.to_string())?;
    let sources = match value {
        Value::Array(items) => items,
        Value::Object(item) if item.contains_key("bookSourceUrl") => vec![Value::Object(item)],
        _ => return Err(tr("请选择阅读书源 JSON，净化规则不能作为书源导入").into()),
    };
    if sources.is_empty() {
        return Err(tr("书源列表为空").into());
    }
    if sources.iter().any(|s| {
        !s.is_object()
            || ["bookSourceName", "bookSourceUrl"]
                .iter()
                .any(|key| s[*key].as_str().is_none_or(|v| v.trim().is_empty()))
    }) {
        return Err(tr("书源缺少名称或地址，未导入任何条目").into());
    }
    Ok(sources)
}
pub(super) fn initial() -> Value {
    json!({"format":"UnityYAMLViewer.Reading", "schema_version":1, "sources":[], "subscriptions":[]})
}
fn repository(url: &reqwest::Url) -> Option<(String, String)> {
    if !url
        .host_str()
        .is_some_and(|host| host.eq_ignore_ascii_case("github.com"))
    {
        return None;
    }
    let segments: Vec<_> = url.path_segments()?.filter(|v| !v.is_empty()).collect();
    if segments.len() != 2 && !(segments.len() == 4 && segments[2..] == ["releases", "latest"]) {
        return None;
    }
    Some((
        segments[0].into(),
        segments[1].trim_end_matches(".git").into(),
    ))
}
fn subscription_url(
    client: &reqwest::blocking::Client,
    url: reqwest::Url,
) -> Result<reqwest::Url, String> {
    let Some((owner, name)) = repository(&url) else {
        return Ok(url);
    };
    let mut api = reqwest::Url::parse("https://api.github.com").unwrap();
    api.path_segments_mut()
        .unwrap()
        .extend(["repos", &owner, &name, "releases", "latest"]);
    let release: Value = serde_json::from_slice(&bytes(
        client
            .get(api)
            .send()
            .and_then(|response| response.error_for_status())
            .map_err(|e| e.to_string())?,
    )?)
    .map_err(|e| e.to_string())?;
    let asset = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets.iter().find(|asset| {
                asset["name"]
                    .as_str()
                    .is_some_and(|name| name.eq_ignore_ascii_case("books.json"))
            })
        })
        .ok_or_else(|| tr("Latest Release 中没有 books.json，请填写书源 JSON 直链").to_owned())?;
    let download = reqwest::Url::parse(
        asset["browser_download_url"]
            .as_str()
            .ok_or("Missing download URL")?,
    )
    .map_err(|e| e.to_string())?;
    if download.scheme() != "https" || download.host_str() != Some("github.com") {
        return Err(tr("无效的 GitHub 附件地址").into());
    }
    Ok(download)
}
pub(super) fn create(path: &Path) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(&initial()).map_err(|e| e.to_string())?;
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    if let Err(error) = file.write_all(&data).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error.to_string());
    }
    Ok(())
}
struct Tab {
    website_name: String,
    website_url: String,
    document: Value,
    original: Vec<u8>,
    valid: bool,
    error: String,
    status: String,
    url: String,
    filter: String,
    pending: Option<mpsc::Receiver<Imported>>,
    workspace: super::workspace::Workspace,
    manage: bool,
    stations: bool,
    project: PathBuf,
    synced_progress: u64,
    progress_sync_time: Option<std::time::Instant>,
}
impl Tab {
    fn load(path: &Path) -> Self {
        let mut tab = Self {
            website_name: String::new(),
            website_url: String::new(),
            document: initial(),
            original: Vec::new(),
            valid: false,
            error: String::new(),
            status: String::new(),
            url: String::new(),
            filter: String::new(),
            pending: None,
            workspace: Default::default(),
            manage: false,
            stations: false,
            project: path.to_owned(),
            synced_progress: 0,
            progress_sync_time: None,
        };
        let result = (|| {
            let data = bytes(fs::File::open(path).map_err(|e| e.to_string())?)?;
            let document: Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
            if document["format"] != "UnityYAMLViewer.Reading"
                || document["schema_version"] != 1
                || !document["sources"].is_array()
                || document.get("subscriptions").is_some_and(|v| {
                    !v.is_array() || v.as_array().unwrap().iter().any(|v| !v.is_string())
                })
            {
                return Err(tr("不支持的阅读工程格式或版本").into());
            }
            if !document["sources"].as_array().unwrap().is_empty() {
                parse(&serde_json::to_vec(&document["sources"]).map_err(|e| e.to_string())?)?;
            }
            Ok((document, data))
        })();
        match result {
            Ok((document, data)) => {
                tab.document = document;
                tab.original = data;
                tab.valid = true;
            }
            Err(error) => tab.error = error,
        }
        tab
    }
    fn sync_progress(&mut self, force: bool) {
        if !self.valid {
            return;
        }
        if force {
            self.workspace.flush();
        }
        if self.synced_progress == self.workspace.progress_version {
            return;
        }
        if !force && self.workspace.scrolling() {
            return;
        }
        if !force
            && self
                .progress_sync_time
                .is_some_and(|time| time.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.progress_sync_time = Some(std::time::Instant::now());
        let snapshot = self.workspace.progress_snapshot();
        if snapshot
            .as_object()
            .unwrap()
            .iter()
            .all(|(id, value)| self.document["reading_progress"][id] == *value)
        {
            self.synced_progress = self.workspace.progress_version;
            return;
        }
        let mut document = self.document.clone();
        if !document["reading_progress"].is_object() {
            document["reading_progress"] = json!({});
        }
        let mut changed = false;
        for (id, value) in snapshot.as_object().unwrap() {
            if document["reading_progress"][id] != *value {
                document["reading_progress"][id] = value.clone();
                changed = true;
            }
        }
        let path = self.project.clone();
        if !changed || self.save(&path, document) {
            self.synced_progress = self.workspace.progress_version;
        }
    }
    fn save(&mut self, path: &Path, document: Value) -> bool {
        let result = (|| {
            let data = serde_json::to_vec_pretty(&document).map_err(|e| e.to_string())?;
            if data.len() as u64 > LIMIT {
                return Err(tr("阅读配置或书源文件过大").into());
            }
            let check = || -> Result<(), String> {
                if fs::read(path).map_err(|e| e.to_string())? != self.original {
                    return Err(tr("工程已被其他程序修改，请重新打开工程后再操作").into());
                }
                Ok(())
            };
            check()?;
            let temporary = path.with_extension(format!(
                "uybk-{}-{}.tmp",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            let mut file = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&temporary)
                .map_err(|e| e.to_string())?;
            let written = file
                .write_all(&data)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string());
            drop(file);
            let result = written
                .and_then(|_| check())
                .and_then(|_| crate::playlist::replace(&temporary, path));
            let _ = fs::remove_file(temporary);
            result?;
            Ok(data)
        })();
        match result {
            Ok(data) => {
                self.original = data;
                self.document = document;
                self.error.clear();
                true
            }
            Err(error) => {
                self.error = error;
                false
            }
        }
    }
    fn import(&mut self, local: Option<PathBuf>, url: String, ctx: &egui::Context) {
        let (send, receive) = mpsc::channel();
        self.pending = Some(receive);
        self.error.clear();
        self.status.clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let (data, subscription) = if let Some(path) = local {
                    (
                        bytes(fs::File::open(path).map_err(|e| e.to_string())?)?,
                        None,
                    )
                } else {
                    let parsed = reqwest::Url::parse(&url).map_err(|e| e.to_string())?;
                    if !matches!(parsed.scheme(), "http" | "https") {
                        return Err(tr("订阅地址仅支持 HTTP 或 HTTPS").into());
                    }
                    let client = reqwest::blocking::Client::builder()
                        .timeout(Duration::from_secs(30))
                        .user_agent("UnityYAMLViewer/reading")
                        .build()
                        .map_err(|e| e.to_string())?;
                    let download = subscription_url(&client, parsed)?;
                    let response = client
                        .get(download)
                        .send()
                        .and_then(|r| r.error_for_status())
                        .map_err(|e| e.to_string())?;
                    (bytes(response)?, Some(url))
                };
                Ok((parse(&data)?, subscription))
            })();
            let _ = send.send(result);
            ctx.request_repaint();
        });
    }
    fn show(&mut self, ui: &mut egui::Ui, path: &Path) {
        let mut content = super::content_area(ui);
        self.show_content(&mut content, path);
    }

    fn show_content(&mut self, ui: &mut egui::Ui, path: &Path) {
        self.workspace
            .enable_sources(self.document["legado_enabled"].as_bool().unwrap_or(true));
        self.workspace.portable(&self.document["reading_progress"]);
        self.sync_progress(false);
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok((sources, subscription)) => {
                            let count = sources.len();
                            let mut document = self.document.clone();
                            let existing = document["sources"].as_array_mut().unwrap();
                            for mut source in sources {
                                let key = source["bookSourceUrl"].as_str().unwrap().trim();
                                if let Some(old) = existing
                                    .iter_mut()
                                    .find(|s| s["bookSourceUrl"].as_str().unwrap().trim() == key)
                                {
                                    if let Some(enabled) = old["enabled"].as_bool() {
                                        source["enabled"] = json!(enabled);
                                    }
                                    *old = source;
                                } else {
                                    existing.push(source);
                                }
                            }
                            if let Some(url) = subscription {
                                if document.get("subscriptions").is_none() {
                                    document["subscriptions"] = json!([]);
                                }
                                let subscriptions =
                                    document["subscriptions"].as_array_mut().unwrap();
                                if !subscriptions.iter().any(|v| v.as_str() == Some(&url)) {
                                    subscriptions.push(json!(url));
                                }
                            }
                            if self.save(path, document) {
                                self.status = format!("{}: {count}", tr("已导入或更新书源"));
                            }
                        }
                        Err(error) => self.error = error,
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.error = tr("书源导入中断").into();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.ctx().request_repaint_after(Duration::from_millis(100))
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            crate::icons::toolbar_symbol(ui, Some("📖"), crate::icons::Icon::Book);
            let external_status = if !self.error.is_empty() {
                Some((self.error.as_str(), true))
            } else if self.manage {
                Some((self.status.as_str(), false))
            } else {
                None
            };
            self.workspace.navigation(
                ui,
                &mut self.manage,
                &mut self.stations,
                if self.document["legado_enabled"].as_bool() == Some(false) {
                    &[]
                } else {
                    self.document["sources"]
                        .as_array()
                        .map(Vec::as_slice)
                        .unwrap_or(&[])
                },
                external_status,
                self.pending.is_some(),
            );
        });

        if !self.valid {
            return;
        }
        if !self.manage {
            self.workspace.show(
                ui,
                path,
                if self.document["legado_enabled"].as_bool() == Some(false) {
                    &[]
                } else {
                    self.document["sources"].as_array().unwrap()
                },
            );
            self.sync_progress(false);
            return;
        }
        if self.stations {
            self.station_page(ui, path);
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("reading_settings")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        let mut enabled = self.document["legado_enabled"].as_bool().unwrap_or(true);
                        ui.horizontal(|ui| {
                            ui.heading(tr("阅读书源（Legado）"));
                            if ui
                                .add_enabled(
                                    self.pending.is_none(),
                                    egui::Checkbox::new(&mut enabled, tr("启用")),
                                )
                                .changed()
                            {
                                let mut document = self.document.clone();
                                document["legado_enabled"] = json!(enabled);
                                if self.save(path, document) {
                                    self.workspace.enable_sources(enabled);
                                }
                            }
                        });
                        ui.label(tr("书源由用户自行添加，程序不内置源。"));
                        self.workspace.download_settings(ui,path);
                        ui.label(tr(
                            "支持小说静态规则、XPath 和部分 Node.js 脚本接口；漫画及登录交互暂不支持。",
                        ));
                        ui.add_enabled_ui(enabled && self.pending.is_none(), |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if ui.button(tr("导入书源 JSON")).clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("JSON", &["json"])
                                        .pick_file()
                                    {
                                        self.import(Some(path), String::new(), ui.ctx());
                                    }
                                }
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.url)
                                        .hint_text(tr("书源 JSON 或 GitHub 仓库地址")),
                                );
                                if ui
                                    .add_enabled(
                                        !self.url.trim().is_empty(),
                                        egui::Button::new(tr("添加或更新订阅")),
                                    )
                                    .clicked()
                                {
                                    self.import(None, self.url.trim().to_owned(), ui.ctx());
                                }
                            });
                            let subscriptions = self.document["subscriptions"]
                                .as_array()
                                .cloned()
                                .unwrap_or_default();
                            for url in subscriptions.iter().filter_map(Value::as_str) {
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button(tr("更新订阅")).clicked() {
                                        self.import(None, url.into(), ui.ctx());
                                    }
                                    ui.label(url);
                                });
                            }
                        });
                        if self.pending.is_some() {
                            ui.spinner();
                        }
                    });
                ui.add_space(8.0);
                if let Some(error) = crate::node_component::card(
                    ui,
                    self.pending.is_some(),
                    tr("阅读与 TVBox 共用 Node.js 组件，用于兼容部分书源脚本。"),
                ) {
                    self.error = error;
                }
            });
    }
    fn station_page(&mut self, ui: &mut egui::Ui, path: &Path) {
        let mut toggle = None;
        let mut remove = None;
        let mut add_website = false;
        egui::ScrollArea::vertical()
            .id_salt("reading_station_management")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let title_width = ui
                                .painter()
                                .layout_no_wrap(
                                    tr("站点管理").to_owned(),
                                    egui::TextStyle::Heading.resolve(ui.style()),
                                    ui.visuals().text_color(),
                                )
                                .size()
                                .x;
                            let gap = ui.spacing().item_spacing.x;
                            let search_width =
                                (ui.available_width() - title_width - gap).clamp(40.0, 280.0);
                            ui.add_space(
                                ((ui.available_width() - title_width - gap - search_width) / 2.0)
                                    .max(0.0),
                            );
                            ui.heading(tr("站点管理"));
                            crate::theme::clearable_text(
                                ui,
                                &mut self.filter,
                                tr("搜索站点"),
                                search_width,
                            );
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.website_name).desired_width(140.0).hint_text(tr("网站名称（可选）")));
                            ui.add(egui::TextEdit::singleline(&mut self.website_url).desired_width(280.0).hint_text(tr("小说网站地址")));
                            add_website = ui.add_enabled(self.pending.is_none() && !self.website_url.trim().is_empty(), egui::Button::new(tr("添加网站"))).clicked();
                        });
                        ui.add_space(6.0);
                        let query = self.filter.trim().to_lowercase();
                        let sources = self.document["sources"].as_array().unwrap();
                        let visible: Vec<_> = sources
                            .iter()
                            .enumerate()
                            .filter(|(_, source)| {
                                query.is_empty()
                                    || format!(
                                        "{} {}",
                                        engine::field(source, "bookSourceName"),
                                        engine::field(source, "bookSourceUrl")
                                    )
                                    .to_lowercase()
                                    .contains(&query)
                            })
                            .collect();
                        let columns = ((ui.available_width() + 16.0) / 356.0)
                            .floor()
                            .clamp(1.0, 4.0) as usize;
                        let rows = visible.len().div_ceil(columns).max(1);
                        ui.columns(columns, |uis| {
                            for (column, ui) in uis.iter_mut().enumerate() {
                                let width = ui.available_width();
                                let height = ui.spacing().interact_size.y;
                                let enabled_width = 34.0;
                                let delete_width = 40.0;
                                let name_width = (width
                                    - enabled_width
                                    - delete_width
                                    - ui.spacing().item_spacing.x * 2.0)
                                    .max(20.0);
                                egui::Grid::new(("reading_station_settings", column))
                                    .striped(true)
                                    .min_col_width(0.0)
                                    .show(ui, |ui| {
                                        for (label, width) in [
                                            ("启用", enabled_width),
                                            ("名称", name_width),
                                            ("删除", delete_width),
                                        ] {
                                            ui.add_sized(
                                                [width, height],
                                                egui::Label::new(
                                                    egui::RichText::new(tr(label)).strong(),
                                                )
                                                .truncate(),
                                            );
                                        }
                                        ui.end_row();
                                        for (index, source) in
                                            visible.iter().skip(column * rows).take(rows)
                                        {
                                            let mut enabled =
                                                source["enabled"].as_bool().unwrap_or(true);
                                            if ui
                                                .add_enabled_ui(self.pending.is_none(), |ui| {
                                                    ui.add_sized(
                                                        [enabled_width, height],
                                                        egui::Checkbox::without_text(&mut enabled),
                                                    )
                                                })
                                                .inner
                                                .changed()
                                            {
                                                toggle = Some((*index, enabled));
                                            }
                                            let name = engine::field(source, "bookSourceName");
                                            let url = engine::field(source, "bookSourceUrl");
                                            ui.add_sized(
                                                [name_width, height],
                                                egui::Label::new(name).truncate(),
                                            )
                                            .on_hover_text(format!("{name}\n{url}"));
                                            if ui
                                                .add_enabled_ui(self.pending.is_none(), |ui| {
                                                    ui.add_sized(
                                                        [delete_width, height],
                                                        egui::Button::new(tr("删除")),
                                                    )
                                                })
                                                .inner
                                                .clicked()
                                            {
                                                remove = Some(*index);
                                            }
                                            ui.end_row();
                                        }
                                    });
                            }
                        });
                        if sources.is_empty() {
                            ui.label(tr("尚未添加书源，请导入 JSON 或添加订阅地址。"));
                        }
                    });
            });
        if add_website {
            match website_source(&self.website_name, &self.website_url) {
                Ok(source) => {
                    let mut document = self.document.clone();
                    let sources = document["sources"].as_array_mut().unwrap();
                    if sources.iter().any(|s| reqwest::Url::parse(engine::field(s, "bookSourceUrl")).ok()
                        == reqwest::Url::parse(engine::field(&source, "bookSourceUrl")).ok()) {
                        self.error = tr("该网站已存在").into();
                    } else {
                        sources.push(source);
                        if self.save(path, document) { self.website_name.clear(); self.website_url.clear(); }
                    }
                }
                Err(error) => self.error = error,
            }
        }
        if toggle.is_some() || remove.is_some() {
            let mut document = self.document.clone();
            if let Some((index, enabled)) = toggle {
                document["sources"][index]["enabled"] = json!(enabled);
            }
            if let Some(index) = remove {
                document["sources"].as_array_mut().unwrap().remove(index);
            }
            self.save(path, document);
        }
    }
}
impl Drop for Tab {
    fn drop(&mut self) {
        self.sync_progress(true);
        if !self.error.is_empty() {
            log::warn!("Reading project: {}", self.error);
        }
    }
}
#[derive(Default)]
pub struct Projects {
    tabs: HashMap<PathBuf, Tab>,
}
impl Projects {
    pub(crate) fn pause_narration(&mut self) {
        for tab in self.tabs.values_mut() {
            tab.workspace.pause_narration();
        }
    }

    pub fn forget(&mut self, path: &Path) {
        if super::is_reader(path) {
            if let Ok(link) = super::reader_link(path) {
                if let Some(tab) = self.tabs.get_mut(&link.project) {
                    tab.workspace.close_reader(&link.book);
                    tab.sync_progress(true);
                }
            }
            return;
        }
        let key = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        self.tabs.remove(&key);
    }
    pub fn show(&mut self, ui: &mut egui::Ui, path: &Path) {
        if super::is_reader(path) {
            match super::reader_link(path) {
                Ok(link) => {
                    let tab = self
                        .tabs
                        .entry(link.project.clone())
                        .or_insert_with(|| Tab::load(&link.project));
                    if tab.valid {
                        tab.workspace.enable_sources(
                            tab.document["legado_enabled"].as_bool().unwrap_or(true),
                        );
                        tab.workspace.portable(&tab.document["reading_progress"]);
                        tab.workspace.show_reader(
                            ui,
                            &link.project,
                            &link.book,
                            &tab.error,
                            if tab.document["legado_enabled"].as_bool() == Some(false) {
                                &[]
                            } else {
                                tab.document["sources"].as_array().unwrap()
                            },
                        );
                        tab.sync_progress(false);
                    } else {
                        let mut content = super::content_area(ui);
                        super::status_badge(&mut content, &tab.error, true);
                    }
                }
                Err(error) => {
                    let mut content = super::content_area(ui);
                    super::status_badge(&mut content, &error, true);
                }
            }
            return;
        }
        let key = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        self.tabs
            .entry(key.clone())
            .or_insert_with(|| Tab::load(&key))
            .show(ui, &key);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn website_can_be_added_without_imported_rules() {
        let source = website_source("Example", "www.example.org/xuanhuan/1.html").unwrap();
        assert_eq!(source["bookSourceUrl"], "https://www.example.org/xuanhuan/1.html");
        assert_eq!(source["bookSourceName"], "Example");
        assert_eq!(source["autoDiscover"], true);
        assert!(source.get("ruleExplore").is_none());
        assert_eq!(website_source("", "https://example.org").unwrap()["bookSourceName"], "example.org");
        assert!(website_source("", "https://user:password@example.org").is_err());
        assert!(website_source("", "file:///C:/test").is_err());
    }
    #[test]
    fn station_grid_shows_multiple_rows_in_each_column() {
        let path = std::env::temp_dir().join(format!(
            "reading-grid-check-{}-missing.uybk",
            std::process::id()
        ));
        let mut tab = Tab::load(&path);
        tab.error.clear();
        tab.document["sources"]=json!((0..36).map(|index|json!({"bookSourceName":format!("Source {index:02}"),"bookSourceUrl":format!("https://example.org/{index}")})).collect::<Vec<_>>());
        let ctx = egui::Context::default();
        let mut names = std::collections::HashSet::new();
        fn collect(shape: &egui::Shape, names: &mut std::collections::HashSet<String>) {
            match shape {
                egui::Shape::Text(text) => {
                    let label = &text.galley.job.text;
                    if label.starts_with("Source ") {
                        names.insert(label.clone());
                    }
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, names)
                    }
                }
                _ => {}
            }
        }
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1200.0, 800.0),
                    )),
                    ..Default::default()
                },
                |ui| tab.station_page(ui, &path),
            );
            names.clear();
            for clipped in &output.shapes {
                collect(&clipped.shape, &mut names);
            }
            output.textures_delta.clear();
        }
        assert_eq!(
            names.len(),
            36,
            "all station rows must be independently visible"
        );
    }

    use super::*;
    #[test]
    fn import_preserves_rules_and_accepts_bom() {
        let data = b"\xef\xbb\xbf[{\"bookSourceName\":\"Example\",\"bookSourceUrl\":\"https://example.invalid\",\"ruleSearch\":{\"bookList\":\".books\"},\"customField\":42}]";
        let sources = parse(data).unwrap();
        assert_eq!(sources[0]["ruleSearch"]["bookList"], ".books");
        assert_eq!(sources[0]["customField"], 42);
        assert_eq!(
            parse(&serde_json::to_vec(&sources[0]).unwrap()).unwrap(),
            sources
        );
    }
    #[test]
    fn rejects_cleanup_rules_and_invalid_batch() {
        assert!(parse(br#"[{"name":"cleanup","pattern":"ad","replacement":""}]"#).is_err());
        assert!(
            parse(br#"[{"bookSourceName":"A","bookSourceUrl":"x"},{"bookSourceName":"B"}]"#)
                .is_err()
        );
        assert!(parse(br#"[]"#).is_err());
        assert!(parse(&serde_json::to_vec(&initial()).unwrap()).is_err());
    }
    #[test]
    fn repository_detection_does_not_misclassify_direct_links() {
        for value in [
            "https://github.com/example/books",
            "https://github.com/example/books/",
            "https://github.com/example/books/releases/latest",
        ] {
            assert_eq!(
                repository(&reqwest::Url::parse(value).unwrap()),
                Some(("example".into(), "books".into()))
            );
        }
        for value in [
            "https://github.com/example/books/releases/latest/download/books.json",
            "https://github.com/example/books/blob/main/books.json",
            "https://github.com.example.invalid/example/books",
        ] {
            assert!(repository(&reqwest::Url::parse(value).unwrap()).is_none());
        }
    }
    #[test]
    fn new_project_is_empty_and_create_does_not_overwrite() {
        let path = std::env::temp_dir().join(format!(
            "reading-create-{}-{}.uybk",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        create(&path).unwrap();
        let original = fs::read(&path).unwrap();
        assert!(create(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        let tab = Tab::load(&path);
        assert!(tab.valid);
        assert!(tab.document["sources"].as_array().unwrap().is_empty());
        fs::remove_file(path).unwrap();
    }
}
