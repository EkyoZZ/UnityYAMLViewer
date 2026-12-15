//! Download original TXT/ZIP/RAR/7z files; never unpack or import them automatically.
use super::engine::{self, Book};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub(super) struct Address {
    desktop: bool,
    pub url: String,
    pub extension: &'static str,
    request: String,
    base: String,
}

fn archive(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"7z\xbc\xaf\x27\x1c") {
        Some("7z")
    } else if data.starts_with(b"Rar!\x1a\x07\x00") || data.starts_with(b"Rar!\x1a\x07\x01\x00") {
        Some("rar")
    } else if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") {
        Some("zip")
    } else {
        None
    }
}
pub(super) fn filename(title: &str, extension: &str) -> String {
    let title: String = engine::book_title(title)
        .chars()
        .take(100)
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let title = title.trim().trim_end_matches(['.', ' ']);
    format!(
        "{}.{}",
        if title.is_empty() { "Novel" } else { title },
        extension
    )
}
pub(super) fn site_metadata(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    let name = parsed
        .path()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        "robots.txt" | "ads.txt" | "app-ads.txt" | "security.txt"
    ) || name.strip_prefix("sitemap").is_some_and(|tail| {
        tail.strip_suffix(".txt").is_some_and(|suffix| {
            suffix.is_empty()
                || suffix.starts_with(['-', '_', '.'])
                || suffix.bytes().all(|b| b.is_ascii_digit())
        })
    })
}

fn url_list(text: &str) -> bool {
    let mut count = 0;
    for line in text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .take(24)
    {
        if !(line.starts_with("http://") || line.starts_with("https://"))
            || line.contains(char::is_whitespace)
            || reqwest::Url::parse(line).is_err()
        {
            return false;
        }
        count += 1;
    }
    count >= 3
}

fn classify(
    data: &[u8],
    url: &str,
    content_type: &str,
    disposition: &str,
) -> Result<Option<&'static str>, String> {
    if let Some(ext) = archive(data) {
        if ext == "zip" {
            zip::ZipArchive::new(std::io::Cursor::new(data)).map_err(|e| e.to_string())?;
        } else if ext == "7z" && data.len() < 32 {
            return Err("7z: incomplete header".into());
        } else if data.len() < 16 {
            return Err("RAR: incomplete header".into());
        }
        return Ok(Some(ext));
    }
    if file_response(
        &data[..data.len().min(2048)],
        url,
        content_type,
        disposition,
    ) == Some("txt")
    {
        let text = engine::decode(data)?;
        if text.trim().is_empty() {
            return Err("下载文件为空".into());
        }
        if text.trim_start().starts_with('<') || url_list(&text) {
            return Ok(None);
        }
        return Ok(Some("txt"));
    }
    Ok(None)
}
fn file_response(data: &[u8], url: &str, kind: &str, disposition: &str) -> Option<&'static str> {
    if let Some(ext) = archive(data) {
        return Some(ext);
    }
    let kind = kind.to_ascii_lowercase();
    if kind.contains("text/html")
        || String::from_utf8_lossy(data)
            .trim_start_matches('\u{feff}')
            .trim_start()
            .starts_with('<')
    {
        return None;
    }
    let path = reqwest::Url::parse(url)
        .map(|u| u.path().to_lowercase())
        .unwrap_or_default();
    let disposition = disposition.to_ascii_lowercase();
    if path.ends_with(".7z")
        || disposition.contains(".7z")
        || kind.contains("x-7z-compressed")
        || path.ends_with(".rar")
        || path.ends_with(".zip")
        || disposition.contains(".rar")
        || disposition.contains(".zip")
    {
        return None;
    }
    if path.ends_with(".txt") || kind.starts_with("text/plain") || disposition.contains(".txt") {
        if site_metadata(url) {
            return None;
        }
        Some("txt")
    } else {
        None
    }
}
fn receive(
    source: &Value,
    url: &str,
    base: &str,
    cancel: &AtomicBool,
    progress: &dyn Fn(u64, u64),
) -> Result<(Vec<u8>, String, String, String), String> {
    let mut response = engine::open_download(source,url,base,cancel)?;
    let final_url = response.url().to_string();
    let kind = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let disposition = response
        .headers()
        .get(reqwest::header::CONTENT_DISPOSITION)
        .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
        .unwrap_or_default();
    let total = response.content_length().unwrap_or(0);
    let mut data = Vec::new();
    response
        .by_ref()
        .take(2048)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    let file = file_response(&data, &final_url, &kind, &disposition).is_some();
    let limit = if file {
        64 * 1024 * 1024
    } else {
        8 * 1024 * 1024
    };
    if total > limit {
        return Err("下载响应超过大小上限".into());
    }
    if file {
        progress(data.len() as u64, total);
    }
    let mut last = Instant::now();
    let mut buffer = [0u8; 16384];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("任务已取消".into());
        }
        let count = response.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            break;
        }
        if (data.len() + count) as u64 > limit {
            return Err("下载响应超过大小上限".into());
        }
        data.extend_from_slice(&buffer[..count]);
        if file && last.elapsed() >= Duration::from_millis(100) {
            progress(data.len() as u64, total);
            last = Instant::now();
        }
    }
    if file {
        progress(data.len() as u64, total);
    }
    let data = engine::unpack_response(data, limit)?;
    Ok((data, final_url, kind, disposition))
}
pub(super) fn fetch(
    source: &Value,
    book: &Book,
    address: &Address,
    cancel: &AtomicBool,
    progress: &dyn Fn(u64, u64),
) -> Result<Vec<u8>, String> {
    super::script::book(book);
    // Reuse the selected link and its referrer, including expiring redirects.
    let source = if address.desktop {
        &Value::Null
    } else {
        source
    };
    let (data, url, kind, disposition) =
        receive(source, &address.request, &address.base, cancel, progress)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("任务已取消".into());
    }
    classify(&data, &url, &kind, &disposition)?
        .filter(|ext| *ext == address.extension)
        .ok_or_else(|| crate::localization::tr("下载文件格式与预期不符").to_owned())?;
    Ok(data)
}

enum Probe {
    File(Address),
    Page(String, Vec<String>),
}
fn probe(
    source: &Value,
    url: &str,
    base: &str,
    depth: usize,
    cancel: &AtomicBool,
) -> Result<Probe, String> {
    let mut response = engine::open_file(source, url, base, "", 1, 64 * 1024 * 1024)?;
    let mut final_url = response.url().clone();
    final_url.set_fragment(None);
    let final_url = final_url.to_string();
    if site_metadata(&final_url) {
        return Ok(Probe::Page(final_url, vec![]));
    }
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
            .unwrap_or_default()
    };
    let kind = header(reqwest::header::CONTENT_TYPE);
    let disposition = header(reqwest::header::CONTENT_DISPOSITION);
    let mut prefix = Vec::new();
    response
        .by_ref()
        .take(2048)
        .read_to_end(&mut prefix)
        .map_err(|e| e.to_string())?;
    if cancel.load(Ordering::Relaxed) {
        return Err("任务已取消".into());
    }
    // The last line of a full probe buffer may be a truncated URL.
    let sample = String::from_utf8_lossy(&prefix);
    let lines = if prefix.len() == 2048 {
        sample
            .rsplit_once('\n')
            .map_or("", |(complete, _)| complete)
    } else {
        &sample
    };
    if url_list(lines) {
        return Ok(Probe::Page(final_url, vec![]));
    }
    if let Some(extension) = file_response(&prefix, &final_url, &kind, &disposition) {
        return Ok(Probe::File(Address {
            desktop: source.is_null(),
            url: final_url,
            extension,
            request: url.into(),
            base: base.into(),
        }));
    }
    if depth >= 2 {
        return Ok(Probe::Page(final_url, vec![]));
    }
    prefix.extend(engine::limited(
        response,
        8 * 1024 * 1024 - prefix.len() as u64,
    )?);
    let data = engine::unpack_response(prefix, 8 * 1024 * 1024)?;
    let links = engine::download_links(
        source,
        engine::decode_response(&data, &kind)?,
        &final_url,
        depth == 0,
    )?;
    Ok(Probe::Page(final_url, links))
}

fn collect_links(
    start: &str,
    cancel: &AtomicBool,
    mut inspect: impl FnMut(&str, &str, usize) -> Result<Probe, String>,
) -> Result<Vec<Address>, String> {
    let mut queue = VecDeque::from([(start.to_owned(), start.to_owned(), 0)]);
    let mut visited = HashSet::new();
    let mut found = Vec::new();
    let mut last_error = None;
    while let Some((url, base, depth)) = queue.pop_front() {
        if cancel.load(Ordering::Relaxed) {
            return Err("任务已取消".into());
        }
        if visited.len() >= 8 {
            break;
        }
        if !visited.insert(url.clone()) {
            continue;
        }
        match inspect(&url, &base, depth) {
            Ok(Probe::File(address)) => {
                if !found.iter().any(|a: &Address| a.url == address.url) {
                    found.push(address)
                }
            }
            Ok(Probe::Page(page, links)) => {
                for link in links.into_iter().take(8) {
                    queue.push_back((link, page.clone(), depth + 1))
                }
            }
            Err(error) => last_error = Some(error),
        }
    }
    if found.is_empty() {
        Err(last_error.unwrap_or_else(|| {
            crate::localization::tr("未解析到 TXT、ZIP、RAR 或 7z 下载地址").into()
        }))
    } else {
        Ok(found)
    }
}

pub(super) fn resolve(
    source: &Value,
    book: &Book,
    cancel: &AtomicBool,
) -> Result<Vec<Address>, String> {
    super::script::book(book);
    // The mobile user agent gets a different list of mirrors.
    if let Some(page) = engine::download_page(&book.url) {
        match collect_links(&page, cancel, |url, base, depth| {
            probe(&Value::Null, url, base, depth, cancel)
        }) {
            Ok(files) => return Ok(files),
            Err(e) if cancel.load(Ordering::Relaxed) => return Err(e),
            Err(_) => {}
        }
    }
    collect_links(&book.url, cancel, |url, base, depth| {
        probe(source, url, base, depth, cancel)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seven_zip_direct_and_redirected_files() {
        let url = "https://example.org/book.7Z?id=1";
        let links = engine::download_links(
            &Value::Null,
            "<a href='/book.7Z?id=1'>A</a>".into(),
            url,
            false,
        )
        .unwrap();
        assert_eq!(links, vec![url]);
        let mut data = [0u8; 32];
        data[..6].copy_from_slice(b"7z\xbc\xaf\x27\x1c");
        assert_eq!(
            file_response(
                &data,
                "https://example.org/get",
                "application/octet-stream",
                ""
            ),
            Some("7z")
        );
        assert_eq!(
            classify(&data, url, "application/x-7z-compressed", "").unwrap(),
            Some("7z")
        );
        assert!(classify(&data[..16], url, "", "").is_err());
        assert_eq!(classify(b"error", url, "text/plain", "").unwrap(), None);
        assert_eq!(filename("书名", "7z"), "书名.7z");
    }
    #[test]
    fn rar_download_is_identified_by_header_not_link_text() {
        let url = "http://file.9191net.com/ebooktxts/20100517/book.rar";
        for data in [
            b"Rar!\x1a\x07\x00abcdefghij".as_slice(),
            b"Rar!\x1a\x07\x01\x00abcdefghij".as_slice(),
        ] {
            assert_eq!(
                file_response(data, url, "application/x-rar-compressed", ""),
                Some("rar")
            );
            assert_eq!(
                classify(data, url, "application/octet-stream", "").unwrap(),
                Some("rar")
            );
        }
        assert_eq!(
            file_response(b"<html>403</html>", url, "application/x-rar-compressed", ""),
            None
        );
        assert_eq!(
            classify(b"<html>403</html>", url, "application/x-rar-compressed", "").unwrap(),
            None
        );
        assert_eq!(filename("书名", "rar"), "书名.rar");
        assert_eq!(
            filename("\r\n 灭世反派假装我娘亲\r\n内容简介\n下载与说明", "rar"),
            "灭世反派假装我娘亲.rar"
        );
    }
    #[test]
    fn alternatives_keep_distinct_files_and_ignore_failed_mirrors() {
        let addresses = collect_links(
            "detail",
            &AtomicBool::new(false),
            |url, base, _| match url {
                "detail" => Ok(Probe::Page(
                    "detail".into(),
                    ["bad", "a", "mirror", "b", "c"].map(String::from).to_vec(),
                )),
                "bad" => Err("403".into()),
                _ => Ok(Probe::File(Address {
                    desktop: false,
                    request: url.into(),
                    base: base.into(),
                    url: if url == "mirror" {
                        "a".into()
                    } else {
                        url.into()
                    },
                    extension: if url == "c" { "txt" } else { "rar" },
                })),
            },
        )
        .unwrap();
        assert_eq!(
            addresses.iter().map(|a| a.url.as_str()).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(addresses[1].request, "b");
        assert_eq!(addresses[1].base, "detail");
    }
    #[test]
    fn rejects_html_disguised_as_text() {
        assert_eq!(
            classify(
                b"<!doctype html><html>login</html>",
                "https://example.org/book.txt",
                "application/octet-stream",
                ""
            )
            .unwrap(),
            None
        );
    }
    #[test]
    fn preserves_original_text_bytes() {
        assert_eq!(
            classify(
                b"Chapter 1\r\nbody",
                "https://example.org/file",
                "application/octet-stream",
                "attachment; filename=novel.txt"
            )
            .unwrap(),
            Some("txt")
        );
        assert_eq!(filename("a/b:c", "txt"), "a_b_c.txt");
    }
    #[test]
    fn recognizes_zip_without_extracting() {
        let empty_zip = b"PK\x05\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
        assert_eq!(
            classify(
                empty_zip,
                "https://example.org/download",
                "application/octet-stream",
                ""
            )
            .unwrap(),
            Some("zip")
        );
    }
    #[test]
    fn download_only_button_is_not_a_chapter_or_an_anchor() {
        let source = serde_json::json!({
            "ruleToc":{"chapterList":"class.ablum_read","chapterName":"tag.a@text"},
            "ruleContent":{"content":"class.downButton@title&&class.downButton@href"}
        });
        assert_eq!(engine::download_mode(&source), engine::DownloadMode::Only);
        let links=engine::download_links(&source,
            "<a href='#down_div'>TXT下载</a><a class='downButton' href='/file/download/id/8062.html'>RAR/ZIP</a>".into(),
            "https://example.org/article/8062.html",true).unwrap();
        assert_eq!(links, ["https://example.org/file/download/id/8062.html"]);
    }
    #[test]
    fn mixed_source_keeps_download_and_reading() {
        let mut source = serde_json::json!({"ruleBookInfo":{"downloadUrls":"a.download@href"}});
        assert_eq!(engine::download_mode(&source), engine::DownloadMode::Only);
        source["ruleToc"] = serde_json::json!({"chapterList":"select@option","chapterUrl":"value"});
        source["ruleContent"] = serde_json::json!({"content":"#Content@html"});
        assert_eq!(
            engine::download_mode(&source),
            engine::DownloadMode::WithReading
        );
        assert_eq!(
            engine::download_mode(&Value::Null),
            engine::DownloadMode::Detect
        );
    }
    #[test]
    fn download_rule_resolves_relative_links() {
        let source = serde_json::json!({"ruleBookInfo":{"downloadUrls":"a.download@href"}});
        let links = engine::download_links(
            &source,
            "<a class='download' href='../files/book.zip'>下载</a>".into(),
            "https://example.org/books/1.html",
            true,
        )
        .unwrap();
        assert_eq!(links, ["https://example.org/files/book.zip"]);
    }
    #[test]
    fn rejects_site_indexes_even_with_generic_download_urls() {
        let links=engine::download_links(&Value::Null,r#"<a href="/sitemap.txt">地图</a><a href="http://down.ibiquw.org/modules/article/packdown.php?id=103883&amp;type=txt">TXT下载</a>"#.into(),"http://www.ibiquw.org/book/103883/",true).unwrap();
        assert_eq!(
            links,
            ["http://down.ibiquw.org/modules/article/packdown.php?id=103883&type=txt"]
        );
        assert!(site_metadata("http://www.ibiquw.org/sitemap.txt"));
        assert!(site_metadata("https://example.org/sub/Sitemap-2.TXT?v=1"));
        let list = b"http://www.ibiquw.org/book/1/\r\nhttp://www.ibiquw.org/book/2/\r\nhttp://www.ibiquw.org/book/3/\r\n";
        assert_eq!(
            classify(list, "https://example.org/get", "text/plain", "").unwrap(),
            None
        );
        assert!(!url_list("https://example.org/\n第一章\n正文"));
    }
    #[test]
    fn fallback_links_exclude_unrelated_navigation() {
        let links = engine::download_links(
            &Value::Null,
            "<a href='/home'>首页</a><a href='/sitemap.txt'>地图</a><a href='/robots.txt'>规则</a><a href='/files/book.txt'>TXT</a><a href='/get/1'>下载</a>"
                .into(),
            "https://example.org/books/1",
            true,
        )
        .unwrap();
        assert_eq!(
            links,
            [
                "https://example.org/files/book.txt",
                "https://example.org/get/1"
            ]
        );
    }
}
