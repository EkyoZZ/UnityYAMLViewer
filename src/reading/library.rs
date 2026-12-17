//! Local cache and reading positions. Does not depend on Android or Legado code.
use super::engine::{self, Book, Chapter};
use crate::localization::tr;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Position {
    pub chapter: usize,
    pub paragraph: usize,
    #[serde(default)]
    pub updated_at: u64,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Record {
    pub id: String,
    pub book: Book,
    pub chapters: Vec<Chapter>,
    #[serde(default)]
    pub toc_repeated: bool,
    pub local: bool,
    #[serde(default = "favorite_default")]
    pub favorite: bool,
    #[serde(default)]
    pub history_hidden: bool,
    #[serde(default)]
    pub position: Position,
}
fn favorite_default() -> bool {
    true
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Settings {
    #[serde(default)]
    pub source_routes: std::collections::BTreeMap<String, u8>,
    #[serde(default)]
    pub expired_certificate_sources: std::collections::BTreeSet<String>,
    #[serde(default = "default_download_threads")]
    pub download_threads: usize,
    pub font: f32,
    pub spacing: f32,
    pub background: usize,
    #[serde(default)]
    pub source_filter: String,
    #[serde(default)]
    pub last_source: String,
    #[serde(default)]
    pub last_category: String,
    #[serde(default)]
    pub search_history: Vec<String>,
    #[serde(default)]
    pub search_all_sources: bool,
    #[serde(default)]
    pub search_exact: bool,
    #[serde(default = "default_toc_width")]
    pub toc_width: f32,
    #[serde(default)]
    pub auto_scroll: bool,
    #[serde(default = "default_scroll_speed")]
    pub scroll_speed: f32,
    #[serde(default)]
    pub auto_next: bool,
    #[serde(default)]
    pub narration: super::narration::Options,
}
fn default_download_threads() -> usize {
    4
}
fn default_scroll_speed() -> f32 {
    30.0
}
fn default_toc_width() -> f32 {
    190.0
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            expired_certificate_sources: Default::default(),
            source_routes: Default::default(),
            font: 20.0,
            download_threads: default_download_threads(),
            spacing: 10.0,
            background: 0,
            source_filter: String::new(),
            last_source: String::new(),
            last_category: String::new(),
            search_history: Vec::new(),
            search_all_sources: false,
            search_exact: false,
            toc_width: default_toc_width(),
            auto_scroll: false,
            scroll_speed: default_scroll_speed(),
            auto_next: false,
            narration: Default::default(),
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Library {
    // A visit does not require a chapter catalog and never sets a reading position.
    #[serde(default)]
    pub(super) visits: Vec<Visit>,
    #[serde(default)]
    pub records: Vec<Record>,
    #[serde(default)]
    pub settings: Settings,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Visit {
    book: Book,
    at_ms: u64,
}
impl Library {
    pub(super) fn visit(&mut self, book: &Book) {
        self.visits
            .retain(|v| v.book.url != book.url || v.book.source != book.source);
        let at_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.visits.push(Visit {
            book: book.clone(),
            at_ms,
        });
    }

    pub(super) fn remove_visit(&mut self, url: &str, source: &str) {
        self.visits
            .retain(|v| v.book.url != url || v.book.source != source);
        for record in &mut self.records {
            if record.book.url == url && record.book.source == source {
                record.history_hidden = true;
            }
        }
    }

    pub(super) fn history(&self) -> Vec<Book> {
        let mut items: Vec<_> = self
            .visits
            .iter()
            .rev()
            .map(|v| (v.at_ms, &v.book))
            .collect();
        items.extend(
            self.records
                .iter()
                .filter(|r| !r.history_hidden && r.position.updated_at > 0)
                .map(|r| (r.position.updated_at.saturating_mul(1000), &r.book)),
        );
        items.sort_by_key(|(time, _)| std::cmp::Reverse(*time));
        let mut seen = std::collections::HashSet::new();
        items
            .into_iter()
            .filter_map(|(_, book)| seen.insert((&book.source, &book.url)).then(|| book.clone()))
            .collect()
    }
}
pub(super) fn root(project: &Path) -> PathBuf {
    project.with_extension("uybk-cache")
}
pub(super) fn id(value: &[u8]) -> String {
    format!("{:x}", Sha256::digest(value))
}
fn directory(root: &Path, record: &Record) -> Result<PathBuf, String> {
    if record.id.len() != 64 || !record.id.bytes().all(|v| v.is_ascii_hexdigit()) {
        return Err(tr("无效的书籍缓存标识").into());
    }
    Ok(root.join(&record.id))
}
pub(super) fn chapter_path(root: &Path, record: &Record, index: usize) -> Result<PathBuf, String> {
    let chapter = record
        .chapters
        .get(index)
        .ok_or_else(|| tr("无效的章节位置").to_owned())?;
    Ok(directory(root, record)?.join(if record.local {
        "text.txt".into()
    } else {
        format!(
            "{}.{}",
            id(chapter.url.as_bytes()),
            if record.book.media == 2 {
                "json"
            } else {
                "txt"
            }
        )
    }))
}
pub(super) fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    fs::create_dir_all(path.parent().ok_or("Missing parent directory")?)
        .map_err(|e| format!("{e}\ncreate_dir_all: {}", path.parent().unwrap().display()))?;
    let temporary = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|e| format!("{e}\ncreate_temp: {}\ntarget: {}", temporary.display(), path.display()))?;
    let result = file
        .write_all(data)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("{e}\nwrite/sync: {}\ntarget: {}", temporary.display(), path.display()));
    drop(file);
    let result = result.and_then(|_| crate::playlist::replace(&temporary, path));
    let _ = fs::remove_file(temporary);
    result
}
pub(super) fn load(root: &Path) -> Result<Library, String> {
    let path = root.join("library.json");
    if !path.exists() {
        return Ok(Library::default());
    }
    let data = engine::limited(
        fs::File::open(path).map_err(|e| e.to_string())?,
        32 * 1024 * 1024,
    )?;
    let mut library: Library = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    for record in &mut library.records {
        directory(root, record)?;
        if record.chapters.is_empty() || record.chapters.len() > 20000 {
            return Err(tr("无效的章节目录").into());
        }
        record.position.chapter = record.position.chapter.min(record.chapters.len() - 1);
    }
    library.settings.toc_width = if library.settings.toc_width.is_finite() {
        library.settings.toc_width.clamp(120.0, 500.0)
    } else {
        default_toc_width()
    };
    library.settings.scroll_speed = if library.settings.scroll_speed.is_finite() {
        library.settings.scroll_speed.clamp(5.0, 200.0)
    } else {
        default_scroll_speed()
    };
    library.settings.search_history.truncate(50);
    library.settings.narration.normalize();
    library.settings.font = library.settings.font.clamp(12.0, 40.0);
    library.settings.spacing = library.settings.spacing.clamp(0.0, 32.0);
    library.settings.background = library.settings.background.min(2);
    Ok(library)
}
pub(super) fn load_expired_certificate_sources(root: &Path) -> std::collections::BTreeSet<String> {
    let read = || -> Result<_, String> {
        let data = engine::limited(fs::File::open(root.join("library.json")).map_err(|e| e.to_string())?, 32 * 1024 * 1024)?;
        let value: serde_json::Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        serde_json::from_value(value["settings"]["expired_certificate_sources"].clone()).map_err(|e| e.to_string())
    };
    read().unwrap_or_default()
}
pub(super) fn load_source_routes(root: &Path) -> std::collections::BTreeMap<String, u8> {
    let read = || -> Result<_, String> {
        let data = engine::limited(fs::File::open(root.join("library.json")).map_err(|e| e.to_string())?, 32 * 1024 * 1024)?;
        let value: serde_json::Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        serde_json::from_value(value["settings"]["source_routes"].clone()).map_err(|e| e.to_string())
    };
    read().unwrap_or_default()
}
pub(super) fn save(root: &Path, library: &Library) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(library).map_err(|e| e.to_string())?;
    if data.len() > 32 * 1024 * 1024 {
        return Err(tr("书架记录过大，未覆盖原文件").into());
    }
    write(&root.join("library.json"), &data)
}
pub(super) fn chapters(text: &str) -> Vec<Chapter> {
    static HEADING: OnceLock<regex::Regex> = OnceLock::new();
    let heading = HEADING.get_or_init(|| regex::Regex::new(r"(?i)^(?:第[零〇一二三四五六七八九十百千万两壹贰叁肆伍陆柒捌玖拾佰仟\d]{1,18}[章节卷部篇回集](?:\s|[：:、.．]|$).{0,70}|第[零〇一二三四五六七八九十百千万两\d]{1,18}[章节回].{0,50}|chapter\s+\d+\b.{0,70}|(?:序章|序言|前言|楔子|引子|尾声|后记|番外)(?:\s.*|[：:].*|\d.*)?)$").unwrap());
    let mut titles = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let name = line.trim();
        if name.chars().count() <= 90 && heading.is_match(name) {
            titles.push((offset, offset + line.len(), name.to_owned()));
        }
        offset += line.len();
    }
    let mut result = Vec::new();
    if let Some((start, _, _)) = titles.first() {
        if !text[..*start].trim().is_empty() {
            result.push(Chapter {
                title: tr("前言").into(),
                start: 0,
                end: *start,
                ..Default::default()
            });
        }
    }
    for (i, (_, start, title)) in titles.iter().enumerate() {
        result.push(Chapter {
            title: title.clone(),
            start: *start,
            end: titles.get(i + 1).map(|v| v.0).unwrap_or(text.len()),
            ..Default::default()
        });
    }
    if result.is_empty() {
        result.push(Chapter {
            title: tr("正文").into(),
            start: 0,
            end: text.len(),
            ..Default::default()
        });
    }
    // Long unstructured chapters are split at UTF-8 boundaries to bound layout work.
    let mut bounded = Vec::new();
    for chapter in result {
        let mut start = chapter.start;
        let mut part = 1;
        while chapter.end.saturating_sub(start) > 32 * 1024 {
            let mut end = start + 32 * 1024;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let mut middle = start + 16 * 1024;
            while !text.is_char_boundary(middle) {
                middle += 1;
            }
            if let Some(newline) = text[middle..end].rfind('\n') {
                end = middle + newline + 1;
            }
            bounded.push(Chapter {
                title: format!("{} ({part})", chapter.title),
                start,
                end,
                ..Default::default()
            });
            start = end;
            part += 1;
        }
        bounded.push(Chapter {
            title: if part == 1 {
                chapter.title
            } else {
                format!("{} ({part})", chapter.title)
            },
            start,
            end: chapter.end,
            ..Default::default()
        });
    }
    bounded
}
pub(super) fn import(root: &Path, path: &Path) -> Result<Record, String> {
    let data = engine::limited(
        fs::File::open(path).map_err(|e| e.to_string())?,
        64 * 1024 * 1024,
    )?;
    let text = engine::decode(&data)?;
    if text.trim().is_empty() {
        return Err(tr("小说正文为空").into());
    }
    if text
        .trim_start()
        .to_ascii_lowercase()
        .starts_with("<!doctype html")
        || text.trim_start().to_ascii_lowercase().starts_with("<html")
    {
        return Err(tr("下载内容是网页，无法作为 TXT 导入").into());
    }
    let book_id = id(text.as_bytes());
    let record = Record {
        id: book_id.clone(),
        book: Book {
            title: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            url: format!("local:{book_id}"),
            ..Default::default()
        },
        chapters: chapters(&text),
        local: true,
        favorite: true,
        ..Default::default()
    };
    if record.chapters.len() > 20000 {
        return Err(tr("章节目录过大").into());
    }
    write(&directory(root, &record)?.join("text.txt"), text.as_bytes())?;
    Ok(record)
}
pub(super) fn body(root: &Path, record: &Record, index: usize) -> Result<String, String> {
    let data = engine::limited(
        fs::File::open(chapter_path(root, record, index)?).map_err(|e| e.to_string())?,
        128 * 1024 * 1024,
    )?;
    let text = std::str::from_utf8(&data).map_err(|e| e.to_string())?;
    if record.local {
        let chapter = &record.chapters[index];
        text.get(chapter.start..chapter.end)
            .map(str::to_owned)
            .ok_or_else(|| tr("本地缓存已变化，请重新导入 TXT").into())
    } else {
        engine::chapter_text(text)
    }
}
pub(super) fn export(
    root: &Path,
    record: &Record,
    destination: &Path,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<(), String> {
    export_available(
        root,
        record,
        destination,
        cancel,
        &std::collections::HashSet::new(),
    )
}
pub(super) fn export_available(
    root: &Path,
    record: &Record,
    destination: &Path,
    cancel: &std::sync::atomic::AtomicBool,
    missing: &std::collections::HashSet<usize>,
) -> Result<(), String> {
    let check_cancel = || {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(tr("任务已取消").to_owned());
        }
        Ok(())
    };
    if record.book.media != 0 {
        return Err(tr("漫画暂不支持导出 TXT").into());
    }
    if record.local {
        let data = engine::limited(
            fs::File::open(chapter_path(root, record, 0)?).map_err(|e| e.to_string())?,
            128 * 1024 * 1024,
        )?;
        std::str::from_utf8(&data).map_err(|e| e.to_string())?;
        check_cancel()?;
        return write(destination, &data);
    }
    // Only skip gaps explicitly accepted by the reader.
    if missing.len() >= record.chapters.len() {
        return Err(tr("没有可导出的正文，请重试。").into());
    }
    for index in 0..record.chapters.len() {
        check_cancel()?;
        if missing.contains(&index) {
            continue;
        }
        if !chapter_path(root, record, index)?.is_file() {
            return Err(format!(
                "{}: {}",
                tr("缺少缓存章节"),
                record.chapters[index].title
            ));
        }
    }
    let mut output = format!("{}\n{}\n\n", record.book.title, record.book.author);
    let layout = if missing.is_empty() {
        super::regroup::build(root, record, cancel)
    } else {
        None
    };
    if let Some(index) = &layout {
        output.push_str(&index.preface);
    }
    for index in 0..layout.as_ref().map_or(record.chapters.len(), |l| l.len()) {
        check_cancel()?;
        if missing.contains(&index) {
            continue;
        }
        let (title, text) = if let Some(layout) = &layout {
            (
                layout.title(index),
                layout.text(root, record, index, cancel)?,
            )
        } else {
            (
                record.chapters[index].title.as_str(),
                body(root, record, index)?,
            )
        };
        output.push_str(title);
        output.push_str("\n\n");
        if layout.is_none() && super::public_pages::suspected(&record.chapters[index], &text) {
            return Err(format!("{title} · {}", tr(super::public_pages::SAMPLE)));
        }
        output.push_str(&text);
        output.push_str("\n\n");
        if output.len() > 128 * 1024 * 1024 {
            return Err(tr("导出 TXT 过大").into());
        }
    }
    check_cancel()?;
    write(destination, output.as_bytes())
}

#[cfg(test)]
mod tests {
    #[test]
    fn expiry_preferences_survive_unrelated_invalid_cached_records() {
        let root = temporary();
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("library.json"), br#"{"records":[{"invalid":true}],"settings":{"expired_certificate_sources":["https://m.example.org"]}}"#).unwrap();
        assert!(load(&root).is_err());
        assert!(load_expired_certificate_sources(&root).contains("https://m.example.org"));
        fs::remove_file(root.join("library.json")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    use super::*;
    fn temporary() -> PathBuf {
        std::env::temp_dir().join(format!(
            "reading-library-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    #[test]
    fn export_converts_old_html_cache_to_plain_paragraphs_without_rewriting_it() {
        let root = temporary();
        let record = Record {
            id: id(b"old-html"),
            book: Book {
                title: "书名".into(),
                author: "作者".into(),
                ..Default::default()
            },
            chapters: vec![
                Chapter {
                    title: "第一章".into(),
                    url: "a".into(),
                    ..Default::default()
                },
                Chapter {
                    title: "第二章".into(),
                    url: "b".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let first = chapter_path(&root, &record, 0).unwrap();
        let second = chapter_path(&root, &record, 1).unwrap();
        let raw = "<p>甲</p><p class='body'>乙<br/>丙</p>";
        write(&first, raw.as_bytes()).unwrap();
        write(
            &second,
            "&lt;p&gt;丁&lt;/p&gt;&lt;p&gt;戊&lt;/p&gt;".as_bytes(),
        )
        .unwrap();
        let destination = root.join("export.txt");
        export(
            &root,
            &record,
            &destination,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(&destination).unwrap(),
            "书名\n作者\n\n第一章\n\n甲\n乙\n丙\n\n第二章\n\n丁\n戊\n\n"
        );
        assert_eq!(fs::read_to_string(&first).unwrap(), raw);
        fs::remove_file(&first).unwrap();
        fs::remove_file(second).unwrap();
        fs::remove_dir(first.parent().unwrap()).unwrap();
        fs::remove_file(destination).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn history_keeps_download_only_visits_without_creating_reading_progress() {
        let root = temporary();
        let mut lib = Library::default();
        let a = Book {
            url: "https://example.org/book".into(),
            source: "a".into(),
            ..Default::default()
        };
        let b = Book {
            source: "b".into(),
            ..a.clone()
        };
        lib.visit(&a);
        lib.visit(&b);
        lib.visit(&a);
        save(&root, &lib).unwrap();
        let mut lib = load(&root).unwrap();
        assert!(lib.records.is_empty());
        let books = lib.history();
        assert_eq!(books.len(), 2);
        assert_eq!(books[0].source, "a");
        lib.records.push(Record {
            book: a.clone(),
            favorite: true,
            position: Position {
                chapter: 7,
                paragraph: 9,
                updated_at: 1,
            },
            ..Default::default()
        });
        assert_eq!(lib.history().len(), 2);
        lib.remove_visit(&a.url, &a.source);
        assert_eq!(lib.history().len(), 1);
        assert!(lib.records[0].favorite);
        assert_eq!(lib.records[0].position.paragraph, 9);
        lib.visit(&a);
        assert_eq!(lib.history().len(), 2);
        fs::remove_file(root.join("library.json")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn missing_chapter_does_not_replace_export_destination() {
        let root = temporary();
        fs::create_dir_all(&root).unwrap();
        let record = Record {
            id: id(b"book"),
            book: Book {
                title: "Book".into(),
                ..Default::default()
            },
            chapters: vec![Chapter {
                title: "Missing".into(),
                url: "https://example.invalid/chapter".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let destination = root.join("export.txt");
        fs::write(&destination, b"original").unwrap();
        assert!(
            export(
                &root,
                &record,
                &destination,
                &std::sync::atomic::AtomicBool::new(false)
            )
            .is_err()
        );
        assert_eq!(fs::read(&destination).unwrap(), b"original");
        fs::remove_file(destination).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn progress_and_settings_survive_reloading() {
        let root = temporary();
        let record = Record {
            id: id(b"book"),
            chapters: vec![Chapter::default(), Chapter::default()],
            position: Position {
                chapter: 1,
                paragraph: 12,
                ..Default::default()
            },
            ..Default::default()
        };
        let library = Library {
            records: vec![record],
            visits: vec![],
            settings: Settings {
                font: 24.0,
                spacing: 12.0,
                background: 1,
                source_filter: "笔趣阁".into(),
                last_source: "https://example.com/".into(),
                last_category: "/rank".into(),
                toc_width: 260.0,
                ..Default::default()
            },
        };
        save(&root, &library).unwrap();
        let restored = load(&root).unwrap();
        assert_eq!(restored.records[0].position.chapter, 1);
        assert_eq!(restored.records[0].position.paragraph, 12);
        assert_eq!(restored.settings.font, 24.0);
        assert_eq!(restored.settings.source_filter, "笔趣阁");
        assert_eq!(restored.settings.last_source, "https://example.com/");
        assert_eq!(restored.settings.last_category, "/rank");
        assert_eq!(restored.settings.toc_width, 260.0);
        fs::remove_file(root.join("library.json")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn chinese_english_and_preface() {
        let text = "介绍\n第一章 开始\n内容\nChapter 2 Next\nEnd";
        let result = chapters(text);
        assert_eq!(result.len(), 3);
        assert_eq!(&text[result[1].start..result[1].end], "内容\n");
    }
    #[test]
    fn long_unicode_text_splits_without_invalid_boundaries() {
        let text = "这是没有章节的小说。".repeat(10000);
        let result = chapters(&text);
        assert!(result.len() > 1);
        assert_eq!(
            result
                .iter()
                .map(|c| text.get(c.start..c.end).unwrap())
                .collect::<String>(),
            text
        );
    }
    #[test]
    fn binary_and_legacy_encoding() {
        assert!(engine::decode(b"abc\0def").is_err());
        let (data, _, _) = encoding_rs::GBK.encode("第一章 开始");
        assert_eq!(engine::decode(&data).unwrap(), "第一章 开始");
    }
}
