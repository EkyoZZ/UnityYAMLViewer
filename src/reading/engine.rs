//! Independent reading rules: CSS, XPath and an optional Node.js compatibility host.
use super::public_pages;
use crate::localization::tr;
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{collections::HashSet, io::Read, time::Duration};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Book {
    pub title: String,
    pub author: String,
    pub cover: String,
    pub intro: String,
    pub kind: String,
    pub latest: String,
    pub url: String,
    pub source: String,
    #[serde(default)]
    pub toc_url: String,
    #[serde(default)]
    pub media: u8,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Chapter {
    #[serde(default)]
    pub locked: bool,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub start: usize,
    #[serde(default)]
    pub end: usize,
}
pub(super) fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}
pub(super) fn client() -> Result<reqwest::blocking::Client, String> {
    client_builder().build().map_err(|e| e.to_string())
}
fn client_builder() -> reqwest::blocking::ClientBuilder {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .user_agent("UnityYAMLViewer/reading")
}

fn handshake_eof(error: &reqwest::Error) -> bool {
    let mut cause = std::error::Error::source(error);
    while let Some(detail) = cause {
        if detail.to_string().eq_ignore_ascii_case("tls handshake eof") {
            return true;
        }
        cause = detail.source();
    }
    false
}
pub(super) fn limited(reader: impl Read, limit: u64) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    reader
        .take(limit + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > limit {
        return Err(tr("阅读响应或文件过大").into());
    }
    Ok(data)
}
/// Some sources explicitly send Accept-Encoding even with automatic decompression off.
/// Check the bytes so a proxy that already decoded the body cannot cause a second pass.
pub(super) fn unpack_response(data: Vec<u8>, limit: u64) -> Result<Vec<u8>, String> {
    if data.starts_with(&[0x1f, 0x8b, 0x08]) {
        return limited(flate2::read::MultiGzDecoder::new(data.as_slice()), limit)
            .map_err(|error| format!("gzip: {error}"));
    }
    Ok(data)
}

pub(super) fn decode(data: &[u8]) -> Result<String, String> {
    decode_with_charset(data, None)
}
pub(super) fn decode_with_charset(
    data: &[u8],
    preferred: Option<&'static encoding_rs::Encoding>,
) -> Result<String, String> {
    let has_bom = data.starts_with(&[255, 254])
        || data.starts_with(&[254, 255])
        || data.starts_with(&[239, 187, 191]);
    let (encoding, data) = if data.starts_with(&[255, 254]) {
        (Some(encoding_rs::UTF_16LE), &data[2..])
    } else if data.starts_with(&[254, 255]) {
        (Some(encoding_rs::UTF_16BE), &data[2..])
    } else if data.starts_with(&[239, 187, 191]) {
        (Some(encoding_rs::UTF_8), &data[3..])
    } else {
        (preferred, data)
    };
    let preferred = encoding
        .and_then(|encoding| encoding.decode_without_bom_handling_and_without_replacement(data));
    if has_bom && preferred.is_none() {
        return Err(tr("无法识别文本编码").into());
    }
    let text = if let Some(text) = preferred {
        text.into_owned()
    } else if let Ok(text) = std::str::from_utf8(data) {
        text.to_owned()
    } else if let Some(text) =
        encoding_rs::GBK.decode_without_bom_handling_and_without_replacement(data)
    {
        text.into_owned()
    } else if let Some(text) =
        encoding_rs::GB18030.decode_without_bom_handling_and_without_replacement(data)
    {
        text.into_owned()
    } else {
        return Err(tr("无法识别文本编码").into());
    };
    if text.contains('\0') {
        return Err(tr("文件包含二进制内容，无法作为小说阅读").into());
    }
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}
fn request_error(error: reqwest::Error) -> String {
    let mut message = error.to_string();
    let mut cause = std::error::Error::source(&error);
    for _ in 0..5 {
        let Some(current) = cause else {
            break;
        };
        let detail = current.to_string();
        if !message.ends_with(&detail) {
            message.push('\n');
            message.push_str(&detail);
        }
        cause = current.source();
    }
    if error.is_connect()
        && (message.to_ascii_lowercase().contains("dns error")
            || message.contains("os error 11001"))
    {
        let host = error
            .url()
            .and_then(|url| url.host_str())
            .unwrap_or_default();
        return format!(
            "{}\n{host}\n{message}",
            tr("书源域名解析失败，请检查网络或更换书源")
        );
    }
    message
}
// A standalone WebView hint can be tried as a normal page. Never drop other options.
fn page_address(raw: &str) -> &str {
    let Some((path, tail)) = raw.rsplit_once(',') else {
        return raw;
    };
    if !tail.contains("webView") {
        return raw;
    }
    static HINT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
        r#"(?ix)^(?:\{|%7b)(?:\s|%20)*(?:"webView"|'webView'|%22webView%22|%27webView%27|webView)(?:\s|%20)*(?::|%3a)(?:\s|%20)*(?:true|false)(?:\s|%20)*(?:\}|%7d)$"#).unwrap()
    });
    if HINT.is_match(tail.trim()) {
        path.trim_end()
    } else {
        raw
    }
}
pub(super) fn absolute(base: &str, url: &str) -> Result<String, String> {
    let base = page_address(base);
    let url = page_address(url);
    if url.trim().contains(['\n', '\r']) {
        return Err("规则返回多个地址，不能拼接为单个URL".into());
    }
    let value = reqwest::Url::parse(base)
        .and_then(|base| base.join(url.trim()))
        .map_err(|e| e.to_string())?;
    if !matches!(value.scheme(), "https" | "http") {
        return Err(tr("书源地址仅支持 HTTP 或 HTTPS").into());
    }
    Ok(value.into())
}
fn static_rule(value: &str) -> Result<(), String> {
    if value.contains("@js:") || value.contains("<js>") || value.starts_with("@put:") {
        super::script::available()?;
    }
    Ok(())
}
fn page_choices(template: &str, page: usize) -> String {
    static CHOICES: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"<([^<>]*),([^<>]*)>").unwrap());
    CHOICES
        .replace_all(template, |captures: &regex::Captures<'_>| {
            if page <= 1 {
                captures[1].to_owned()
            } else {
                captures[2].to_owned()
            }
        })
        .into_owned()
}
fn category_template(spec: &str, page: usize) -> String {
    let zero = page.saturating_sub(1).to_string();
    spec.replace("{{page - 1}}", &zero)
        .replace("{{page-1}}", &zero)
}

pub(super) fn category_web_url(base: &str, spec: &str) -> Option<String> {
    let raw = category_target(base, spec)?;
    let url = reqwest::Url::parse(&raw).ok()?;
    Some(
        bqg_book(&url)
            .or_else(|| desktop_host(url))
            .map(String::from)
            .unwrap_or(raw),
    )
}
fn bqg_book(url: &reqwest::Url) -> Option<reqwest::Url> {
    if url.domain() != Some("m.bqg6.xyz") || url.query().is_some() {
        return None;
    }
    let id = url
        .path()
        .strip_prefix("/info-")?
        .strip_suffix('/')?
        .parse::<u64>()
        .ok()?;
    let mut desktop = desktop_host(url.clone())?;
    desktop.set_path(&format!("/{}_{id}/", id / 1000));
    Some(desktop)
}
fn category_target(base: &str, spec: &str) -> Option<String> {
    let spec = spec
        .strip_prefix("builtin:")
        .or_else(|| spec.strip_prefix("auto:"))
        .unwrap_or(spec);
    let home = absolute(base, "").ok()?;
    let spec = spec.trim();
    if spec.starts_with("@js:") || spec.contains("<js>") || spec.contains(",{") {
        return Some(home);
    }
    let path = page_choices(&category_template(spec, 1), 1).replace("{{page}}", "1");
    if path.contains("{{") || path.contains(['<', '>']) {
        return Some(home);
    }
    Some(absolute(base, &path).unwrap_or(home))
}
fn page_request(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    limit: u64,
) -> Result<reqwest::blocking::RequestBuilder, String> {
    super::script::request(source, base, key, page);
    let spec = page_choices(spec, page);
    let spec = if let Some(code) = spec.trim().strip_prefix("@js:") {
        super::script::string(super::script::eval(code, Value::Null, "")?)
    } else {
        spec
    };
    let encoded: String = key
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                (byte as char).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect();
    let spec = spec
        .replace("{{key}}", &encoded)
        .replace("{{page}}", &page.to_string());
    let spec = super::script::expand(&spec)?;
    let spec = page_address(&spec);
    let (url, options) = if let Some((url, options)) = spec.split_once(",{") {
        (
            url.trim(),
            serde_json::from_str::<Value>(&format!("{{{options}")).map_err(|e| e.to_string())?,
        )
    } else {
        (spec.trim(), Value::Null)
    };
    if options["webView"].as_bool() == Some(true)
        || options.get("webJs").is_some()
        || options
            .get("charset")
            .is_some_and(|v| v.as_str().is_some_and(|v| !v.eq_ignore_ascii_case("utf-8")))
    {
        return Err(tr("此请求需要浏览器、脚本或特殊编码，当前暂不支持").into());
    }
    let url = absolute(base, url)?;
    let client = client()?;
    let method = field(&options, "method");
    let mut request = if method.eq_ignore_ascii_case("POST") {
        client
            .post(&url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(field(&options, "body").to_owned())
    } else if method.is_empty() || method.eq_ignore_ascii_case("GET") {
        client.get(&url)
    } else {
        return Err(tr("此请求方法暂不支持").into());
    };
    for header in [source.get("header"), options.get("headers")] {
        if let Some(header) = header.filter(|value| !value.is_null()) {
            let owned;
            let header = if let Some(text) = header.as_str() {
                if text.trim().is_empty() {
                    continue;
                }
                let generated;
                let text = if let Some(code) = text.trim().strip_prefix("@js:") {
                    generated = super::script::string(super::script::eval(code, Value::Null, "")?);
                    &generated
                } else {
                    text
                };
                owned = serde_json::from_str::<Value>(text)
                    .map_err(|e| format!("{} ({e})", tr("书源请求头格式不支持")))?;
                &owned
            } else {
                header
            };
            let object = header
                .as_object()
                .ok_or_else(|| tr("书源请求头格式不支持").to_owned())?;
            for (name, value) in object {
                request = request.header(name, value.as_str().ok_or("Invalid header value")?);
            }
        }
    }
    if limit > 8 * 1024 * 1024 {
        request = request.header(reqwest::header::REFERER, base);
    }
    if !field(&options, "js").trim().is_empty() {
        super::script::eval(field(&options, "js"), Value::Null, "")?;
    }
    Ok(request)
}
pub(super) fn open_download(
    source: &Value,
    url: &str,
    base: &str,
    cancel: &AtomicBool,
) -> Result<reqwest::blocking::Response, String> {
    let (client, request) = page_request(source, url, base, "", 1, 64 * 1024 * 1024)?.build_split();
    let request = request.map_err(request_error)?;
    let retry = if request.method() == reqwest::Method::GET {
        request.try_clone()
    } else {
        None
    };
    let response = match client.execute(request) {
        Err(error) if error.is_timeout() && retry.is_some() => {
            if cancel.load(Ordering::Relaxed) {
                return Err(tr("任务已取消").into());
            }
            client.execute(retry.unwrap())
        }
        result => result,
    };
    response
        .and_then(|r| r.error_for_status())
        .map_err(|error| {
            let hint = if error.is_timeout() {
                Some(tr("原站下载超时，请稍后重试"))
            } else if error.status() == Some(reqwest::StatusCode::FORBIDDEN) {
                Some(tr("原站拒绝下载（403），可尝试网页浏览"))
            } else {
                None
            };
            let detail = request_error(error);
            if let Some(hint) = hint {
                format!("{hint}\n{detail}")
            } else {
                detail
            }
        })
}
pub(super) fn open_file(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    limit: u64,
) -> Result<reqwest::blocking::Response, String> {
    let response = page_request(source, spec, base, key, page, limit)?
        .send()
        .and_then(|response| response.error_for_status())
        .map_err(request_error)?;
    Ok(response)
}
pub(super) fn fetch_file(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    limit: u64,
) -> Result<(Vec<u8>, String, String, String), String> {
    let response = open_file(source, spec, base, key, page, limit)?;
    response_data(response, limit)
}
fn response_data(
    response: reqwest::blocking::Response,
    limit: u64,
) -> Result<(Vec<u8>, String, String, String), String> {
    let final_url = response.url().to_string();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let disposition = response
        .headers()
        .get(reqwest::header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let data = unpack_response(limited(response, limit)?, limit)
        .map_err(|error| format!("{error}\nURL: {final_url}"))?;
    Ok((data, final_url, content_type, disposition))
}
pub(super) fn decode_response(data: &[u8], content_type: &str) -> Result<String, String> {
    let header = content_type.split(';').skip(1).find_map(|part| {
        let (name, value) = part.split_once('=')?;
        if !name.trim().eq_ignore_ascii_case("charset") {
            return None;
        }
        encoding_rs::Encoding::for_label(value.trim().trim_matches(['"', '\'']).as_bytes())
    });
    let encoding = header.or_else(|| {
        static META: std::sync::LazyLock<regex::bytes::Regex> = std::sync::LazyLock::new(|| {
            regex::bytes::Regex::new(r#"(?i-u)<meta\s[^>]*?\bcharset\s*=\s*["']?\s*([a-z0-9._-]+)"#)
                .unwrap()
        });
        let label = META.captures(&data[..data.len().min(4096)])?;
        encoding_rs::Encoding::for_label(&label[1])
    });
    decode_with_charset(data, encoding)
}
pub(super) fn fetch(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
) -> Result<(String, String), String> {
    let (data, final_url, content_type, _) =
        fetch_file(source, spec, base, key, page, 8 * 1024 * 1024)?;
    decoded_page(data, final_url, content_type)
}
fn decoded_page(
    data: Vec<u8>,
    final_url: String,
    content_type: String,
) -> Result<(String, String), String> {
    let text = decode_response(&data, &content_type).map_err(|error| {
        let prefix = data
            .iter()
            .take(16)
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        format!(
            "{error}\nURL: {final_url}\nContent-Type: {content_type}\nBytes: {}\nPrefix: {prefix}",
            data.len()
        )
    })?;
    super::script::base(&final_url);
    Ok((text, final_url))
}
// Only try a sibling host for public page requests. Keep downloads and signed requests intact.
fn desktop_url(request: &reqwest::blocking::Request) -> Option<reqwest::Url> {
    if request.method() != reqwest::Method::GET
        || request.headers().keys().any(|key| {
            !matches!(
                key.as_str(),
                "accept" | "accept-language" | "accept-encoding" | "user-agent" | "cache-control"
            )
        })
    {
        return None;
    }
    desktop_host(request.url().clone())
}
fn desktop_host(mut url: reqwest::Url) -> Option<reqwest::Url> {
    let domain = url.domain()?.strip_prefix("m.")?;
    if !domain.contains('.')
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query_pairs().any(|(key, _)| {
            matches!(
                key.to_ascii_lowercase().as_str(),
                "token"
                    | "access_token"
                    | "auth"
                    | "key"
                    | "api_key"
                    | "apikey"
                    | "sign"
                    | "signature"
                    | "session"
                    | "sid"
                    | "password"
                    | "cookie"
            )
        })
    {
        return None;
    }
    let host = format!("www.{domain}");
    url.set_host(Some(&host)).ok()?;
    Some(url)
}

fn chapter_key(raw: &str) -> String {
    let raw = page_address(raw);
    if let Ok(mut url) = reqwest::Url::parse(raw)
        && let Some(domain) = url.domain().and_then(|h| h.strip_prefix("m."))
        && domain.contains('.')
    {
        let host = format!("www.{domain}");
        if url.set_host(Some(&host)).is_ok() {
            return url.into();
        }
    }
    raw.to_owned()
}

fn mobile_sibling(source: &Value, url: &reqwest::Url) -> Option<reqwest::Url> {
    let origin = reqwest::Url::parse(field(source, "bookSourceUrl")).ok()?;
    let mut mobile = url.clone();
    mobile.set_host(Some(origin.domain()?)).ok()?;
    (mobile.origin() == origin.origin() && desktop_host(mobile.clone())?.eq(url)).then_some(mobile)
}

fn read_page<T>(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    parse: impl FnMut(String, String, bool) -> Result<T, String>,
) -> Result<T, String> {
    read_page_with_retry(source, spec, base, key, page, None, parse)
}
fn read_page_with_retry<T>(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    retry: Option<&AtomicBool>,
    mut parse: impl FnMut(String, String, bool) -> Result<T, String>,
) -> Result<T, String> {
    const LIMIT: u64 = 8 * 1024 * 1024;
    let (client, request) = page_request(source, spec, base, key, page, LIMIT)?.build_split();
    let request = request.map_err(request_error)?;
    let base_url = request.url().to_string();
    let mut read = |req: reqwest::blocking::Request, desktop: bool| {
        let candidate = req.url().clone();
        let tls_retry = req.url().scheme() == "https"
            && req.method() == reqwest::Method::GET
            && req.body().is_none()
            && key.is_empty();
        let backup =
            if tls_retry || (retry.is_some() && !desktop && req.method() == reqwest::Method::GET) {
                req.try_clone()
            } else {
                None
            };
        let response = client
            .execute(req)
            .or_else(|error| {
                let Some(req) = backup else { return Err(error) };
                if retry.is_some_and(|cancel| cancel.load(Ordering::Relaxed)) {
                    return Err(error);
                }
                // Some servers close the handshake before replying to a modern ClientHello.
                // Keep certificate and hostname validation, never retry a certificate error.
                if tls_retry && error.is_connect() && handshake_eof(&error) {
                    let version = reqwest::tls::Version::TLS_1_2;
                    return client_builder()
                        .min_tls_version(version)
                        .max_tls_version(version)
                        .build()?
                        .execute(req);
                }
                if error.is_timeout() && !desktop && retry.is_some() {
                    return client.execute(req);
                }
                Err(error)
            })
            .and_then(|r| r.error_for_status())
            .map_err(request_error)?;
        let (data, url, kind, _) = response_data(response, LIMIT)?;
        // Preserve the original address for relative links and cache keys unless redirected.
        let url = if desktop && candidate.as_str() == url {
            base_url.clone()
        } else {
            url
        };
        let (text, url) = decoded_page(data, url, kind)?;
        parse(text, url, desktop)
    };
    if let Some(url) = desktop_url(&request)
        && let Some(mut pc) = request.try_clone()
    {
        *pc.url_mut() = url;
        pc.headers_mut().insert(
            reqwest::header::USER_AGENT,
            reqwest::header::HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) UnityYAMLViewer/reading",
            ),
        );
        match read(pc, true) {
            Ok(result) => return Ok(result),
            Err(error) if public_pages::terminal(&error) => return Err(error),
            Err(error) => {
                super::script::request(source, base, key, page);
                return read(request, false).map_err(|mobile| {
                    if error.is_empty() || error == mobile || public_pages::terminal(&mobile) {
                        mobile
                    } else {
                        format!("www · {error}\nm · {mobile}")
                    }
                });
            }
        }
    }
    if let Some(mobile) = mobile_sibling(source, request.url())
        && let Some(mut fallback) = request.try_clone()
    {
        *fallback.url_mut() = mobile;
        if desktop_url(&fallback).as_ref() == Some(request.url()) {
            match read(request, true) {
                Ok(v) => return Ok(v),
                Err(error) if public_pages::terminal(&error) => return Err(error),
                Err(_) => super::script::request(source, base, key, page),
            }
            return read(fallback, false);
        }
    }
    read(request, false)
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum DownloadMode {
    #[default]
    Detect,
    WithReading,
    Only,
}

pub(super) fn download_mode(source: &Value) -> DownloadMode {
    let content = field(&source["ruleContent"], "content").trim();
    let toc = &source["ruleToc"];
    // Some sources put the file button in the body rule and have no chapter URLs.
    let button = content.split("&&").all(|part| {
        matches!(
            part.trim(),
            "class.downButton@title"
                | "class.downButton@href"
                | ".downButton@title"
                | ".downButton@href"
        )
    }) && content.contains("@href");
    let declared = !field(&source["ruleBookInfo"], "downloadUrls")
        .trim()
        .is_empty();
    if button && field(toc, "chapterUrl").trim().is_empty()
        || declared && (content.is_empty() || field(toc, "chapterList").trim().is_empty())
    {
        DownloadMode::Only
    } else if declared || button {
        DownloadMode::WithReading
    } else {
        DownloadMode::Detect
    }
}

fn jiujiu(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| {
        matches!(
            u.host_str(),
            Some(
                "m.jjjxsw.com"
                    | "m.ijjjxsw.com"
                    | "m.ijjxsxzw.com"
                    | "www.ijjxsxzw.com"
                    | "ijjxsxzw.com"
            )
        )
    })
}

pub(super) fn download_page(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url).ok()?;
    if !matches!(
        parsed.host_str(),
        Some("m.ijjxsxzw.com" | "www.ijjxsxzw.com" | "ijjxsxzw.com")
    ) {
        return None;
    }
    let id = parsed.path().strip_prefix("/txt/")?.strip_suffix(".html")?;
    let id = id.strip_prefix("dl-").unwrap_or(id);
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!("https://www.ijjxsxzw.com/txt/dl-{id}.html"))
}

fn jiujiu_directory(url: &str) -> Option<String> {
    if !jiujiu(url) {
        return None;
    }
    let parsed = reqwest::Url::parse(url).ok()?;
    let id = if let Some(path) = parsed.path().strip_prefix("/read/") {
        path.split_once('/')?.0
    } else {
        parsed.path().strip_prefix("/txt/")?.strip_suffix(".html")?
    };
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(parsed.join(&format!("/read/{id}/")).ok()?.into())
}

pub(super) fn download_links(
    source: &Value,
    text: String,
    base: &str,
    rules: bool,
) -> Result<Vec<String>, String> {
    let mut links = Vec::new();
    if jiujiu(base) {
        let html = Html::parse_document(&text);
        for a in html.select(&Selector::parse("a[href]").unwrap()) {
            let href = a.value().attr("href").unwrap_or_default();
            if href.starts_with("/txt/dl-") || href.contains("/e/DownSys/doaction.php?") {
                if let Ok(url) = absolute(base, href) {
                    links.push(url);
                }
            }
        }
        if !links.is_empty() {
            return Ok(links);
        }
    }
    let rule = field(&source["ruleBookInfo"], "downloadUrls");
    if rules && !rule.trim().is_empty() {
        super::script::base(base);
        let node = Node::page(text.clone());
        let init = field(&source["ruleBookInfo"], "init");
        if !init.trim().is_empty() {
            node.text(init)?;
        }
        for link in node
            .text(rule)?
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let url = absolute(base, link)?;
            if !super::downloads::site_metadata(&url) {
                links.push(url);
            }
        }
    }
    if links.is_empty() {
        let html = Html::parse_document(&text);
        for element in html.select(&Selector::parse("a[href]").unwrap()) {
            let href = element.value().attr("href").unwrap_or_default().trim();
            if href.is_empty() || href.starts_with('#') {
                continue;
            }
            let label = element.text().collect::<String>().to_lowercase();
            if let Ok(url) = absolute(base, href) {
                if super::downloads::site_metadata(&url) {
                    continue;
                }
                let path = reqwest::Url::parse(&url)
                    .map(|u| u.path().to_lowercase())
                    .unwrap_or_default();
                if path.ends_with(".txt")
                    || path.ends_with(".zip")
                    || path.ends_with(".rar")
                    || path.ends_with(".7z")
                    || element
                        .value()
                        .classes()
                        .any(|class| class.eq_ignore_ascii_case("downButton"))
                    || element.value().attr("download").is_some()
                    || (!path.contains("/article/detail/")
                        && (label.contains("下载") || label.contains("download")))
                {
                    if !links.contains(&url) {
                        links.push(url);
                    }
                }
            }
            if links.len() >= 32 {
                break;
            }
        }
    }
    Ok(links)
}

#[derive(Clone)]
enum Node {
    Html(String),
    Json(Value),
}
impl Node {
    fn url(&self, rule: &str) -> Result<String, String> {
        Ok(self
            .text(rule)?
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("")
            .to_owned())
    }
    fn raw(&self) -> String {
        match self {
            Self::Html(text) => text.clone(),
            Self::Json(value) => super::script::string(value.clone()),
        }
    }
    fn scripted(&self, rule: &str) -> Result<Option<Value>, String> {
        if rule.trim().starts_with("@put:") {
            return Ok(None);
        }
        let marker = rule
            .find("@js:")
            .map(|i| (i, 4, false))
            .or_else(|| rule.find("<js>").map(|i| (i, 4, true)));
        if let Some((position, length, closed)) = marker {
            let input = if position == 0 {
                Value::String(self.raw())
            } else {
                Value::String(self.text(&rule[..position])?)
            };
            let tail = &rule[position + length..];
            let (code, suffix) = if closed {
                tail.split_once("</js>").ok_or("脚本缺少</js>")?
            } else {
                script_tail(tail)
            };
            let value = super::script::eval(code, input, &self.raw())?;
            return if suffix.trim().is_empty() {
                Ok(Some(value))
            } else if suffix.trim_start().starts_with("##") {
                Ok(Some(Value::String(script_replace(
                    &super::script::string(value),
                    suffix,
                )?)))
            } else {
                Ok(Some(Value::String(Node::Json(value).text(suffix)?)))
            };
        }
        Ok(None)
    }
    fn page(text: String) -> Self {
        serde_json::from_str(&text)
            .map(Self::Json)
            .unwrap_or(Self::Html(text))
    }
    fn list(&self, rule: &str) -> Result<Vec<Node>, String> {
        if let Some(value) = self.scripted(rule)? {
            return Ok(match value {
                Value::Array(items) => items
                    .into_iter()
                    .map(|v| {
                        if let Value::String(text) = v {
                            Self::page(text)
                        } else {
                            Self::Json(v)
                        }
                    })
                    .collect(),
                Value::Null => Vec::new(),
                other => vec![Self::Json(other)],
            });
        }
        if super::xpath::is_rule(rule) {
            return Ok(super::xpath::select(&self.raw(), rule, true)?
                .into_iter()
                .map(Self::page)
                .collect());
        }
        static_rule(rule)?;
        match self {
            Self::Json(value) => Ok(json_select(value, rule)?
                .into_iter()
                .flat_map(|value| match value {
                    Value::Array(items) => items,
                    other => vec![other],
                })
                .map(Self::Json)
                .collect()),
            Self::Html(text) => {
                let html = Html::parse_fragment(text);
                let selected = select(html.root_element(), rule, None)?;
                if selected.len() > 20000 {
                    return Err(tr("解析出的列表过大").into());
                }
                let mut total = 0;
                let mut result = Vec::new();
                for element in selected {
                    let html = element.html();
                    total += html.len();
                    if total > 32 * 1024 * 1024 {
                        return Err(tr("解析出的列表过大").into());
                    }
                    result.push(Self::Html(html));
                }
                Ok(result)
            }
        }
    }
    fn text(&self, rule: &str) -> Result<String, String> {
        if let Some(value) = self.scripted(rule)? {
            return Ok(super::script::string(value));
        }
        if let Some(raw) = rule.trim().strip_prefix("##") {
            let mut parts = raw.split("##");
            let pattern = parts.next().unwrap_or_default();
            let template = parts.next().unwrap_or_default();
            let replacement = if template.contains("{{") {
                super::script::expand_text(template, &self.raw())?
            } else {
                template.to_owned()
            };
            return replace_rule(&self.raw(), pattern, &replacement, parts.next().is_some());
        }
        if rule.contains("{{") {
            // A replacement after the last expression applies to the combined
            // value. Never interpret hashes from the fetched content as rules.
            if let Some(end) = rule.rfind("}}") {
                let tail = end + 2;
                if let Some(offset) = rule[tail..].find("##") {
                    let (template, suffix) = rule.split_at(tail + offset);
                    let value = super::script::expand_text(template, &self.raw())?;
                    let parts: Vec<_> = suffix[2..].split("##").collect();
                    if parts[0].is_empty() {
                        return Ok(value);
                    }
                    return replace_rule(
                        &value,
                        parts[0],
                        parts.get(1).copied().unwrap_or(""),
                        parts.len() > 2,
                    );
                }
            }
            return super::script::expand_text(rule, &self.raw());
        }
        if let Some(name) = rule
            .trim()
            .strip_prefix("@get:{")
            .and_then(|s| s.strip_suffix('}'))
        {
            return Ok(super::script::get(name));
        }
        if let Some(object) = rule.trim().strip_prefix("@put:") {
            let values = super::script::eval(
                &format!("({object})"),
                Value::String(self.raw()),
                &self.raw(),
            )?;
            let values = values.as_object().ok_or("@put需要键值对象")?;
            for (key, rule) in values {
                super::script::put(
                    key,
                    &self.text(rule.as_str().ok_or("@put值必须是规则字符串")?)?,
                )?;
            }
            return Ok(String::new());
        }
        if rule.trim().is_empty() {
            return Ok(String::new());
        }
        static_rule(rule)?;
        for alternative in rule.split("||") {
            let parts: Vec<_> = alternative.split("##").collect();
            let mut joined = Vec::new();
            for rule in parts[0].split("&&") {
                let text = match self {
                    Self::Json(value) => json_select(value, rule)?
                        .iter()
                        .map(|value| {
                            value
                                .as_str()
                                .map(str::to_owned)
                                .unwrap_or_else(|| value.to_string())
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                    Self::Html(text) if super::xpath::is_rule(rule) => {
                        super::xpath::select(text, rule, false)?.join("\n")
                    }
                    Self::Html(text) => {
                        let html = Html::parse_fragment(text);
                        let mut steps: Vec<_> = rule
                            .trim()
                            .trim_start_matches("@css:")
                            .split('@')
                            .filter(|s| !s.is_empty())
                            .collect();
                        let last = steps.last().copied().unwrap_or("text");
                        let output = if steps.len() > 1
                            || matches!(
                                last,
                                "text"
                                    | "textNodes"
                                    | "html"
                                    | "ownText"
                                    | "href"
                                    | "src"
                                    | "content"
                                    | "title"
                            ) {
                            steps.pop().unwrap_or("text")
                        } else {
                            "text"
                        };
                        let selected = if steps.is_empty() {
                            vec![html.root_element()]
                        } else {
                            select(html.root_element(), &steps.join("@"), Some(output))?
                        };
                        selected
                            .iter()
                            .map(|element| match output {
                                "text" | "textNodes" | "html" => plain(*element),
                                "ownText" => element
                                    .children()
                                    .filter_map(|node| {
                                        node.value().as_text().map(|s| s.to_string())
                                    })
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                                attribute => element
                                    .value()
                                    .attr(attribute)
                                    .or_else(|| {
                                        element
                                            .select(&Selector::parse("*").unwrap())
                                            .find_map(|child| child.value().attr(attribute))
                                    })
                                    .unwrap_or_default()
                                    .to_owned(),
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    }
                };
                if !text.trim().is_empty() {
                    joined.push(text);
                }
            }
            let mut result = joined.join("\n");
            if let Some(pattern) = parts.get(1).filter(|p| !p.is_empty()) {
                result = replace_rule(
                    &result,
                    pattern,
                    parts.get(2).copied().unwrap_or(""),
                    parts.len() > 3,
                )?;
            }
            if !result.trim().is_empty() {
                return Ok(result.trim().into());
            }
        }
        Ok(String::new())
    }
}
fn script_tail(code: &str) -> (&str, &str) {
    code.split_once("\n##")
        .map_or((code, ""), |(head, _)| (head, &code[head.len() + 1..]))
}
fn script_replace(text: &str, suffix: &str) -> Result<String, String> {
    let Some(raw) = suffix.trim_start().strip_prefix("##") else {
        return Ok(text.to_owned());
    };
    let mut parts = raw.split("##");
    replace_rule(
        text,
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
        parts.next().is_some(),
    )
}
fn title_batch(items: &[Node], rule: &str) -> Result<Option<Vec<String>>, String> {
    let Some((prefix, tail)) = rule.split_once("@js:") else {
        return Ok(None);
    };
    let (code, suffix) = script_tail(tail);
    let mut lines = code.trim().lines();
    if items.is_empty()
        || prefix.trim() != "text"
        || lines.next() != Some("result")
        || !code.contains("java.toNumChapter(result)")
        || !lines.all(|line| line.trim().starts_with(".replace(") && line.trim().ends_with(')'))
    {
        return Ok(None);
    }
    let input = items
        .iter()
        .map(|item| item.text("text").map(Value::String))
        .collect::<Result<Vec<_>, _>>()?;
    let value = super::script::eval(
        &format!("result.map(result=>({code}\n))"),
        Value::Array(input),
        "",
    )?;
    let titles = value
        .as_array()
        .filter(|a| a.len() == items.len())
        .ok_or("chapterName · 数量不匹配")?;
    titles
        .iter()
        .map(|v| script_replace(v.as_str().ok_or("chapterName · 格式错误")?, suffix))
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}
fn replace_rule(
    text: &str,
    pattern: &str,
    replacement: &str,
    capture_only: bool,
) -> Result<String, String> {
    match regex::Regex::new(pattern) {
        Ok(regex) => {
            // Java replacement groups stop at the first non-digit, including '_'.
            static GROUP: std::sync::LazyLock<regex::Regex> =
                std::sync::LazyLock::new(|| regex::Regex::new(r"\$([0-9]+)([a-zA-Z_])").unwrap());
            let expanded = GROUP.replace_all(replacement, |c: &regex::Captures<'_>| {
                format!("${{{}}}{}", &c[1], &c[2])
            });
            let replacement = expanded.as_ref();
            if capture_only {
                let mut output = String::new();
                if let Some(captures) = regex.captures(text) {
                    captures.expand(replacement, &mut output);
                }
                Ok(output)
            } else {
                Ok(regex.replace_all(text, replacement).into_owned())
            }
        }
        Err(error) => {
            super::script::available().map_err(|_| {
                format!(
                    "{}: {error}\n{}",
                    tr("此正则规则暂不支持"),
                    tr("请先在设置中下载或选择 Node.js 组件")
                )
            })?;
            let code = format!(
                "({})({},{},{})",
                include_str!("regex_compat.js"),
                serde_json::to_string(pattern).map_err(|e| e.to_string())?,
                serde_json::to_string(replacement).map_err(|e| e.to_string())?,
                capture_only
            );
            Ok(super::script::string(super::script::eval_without_library(
                &code,
                Value::String(text.to_owned()),
                text,
            )?))
        }
    }
}

pub(super) fn extract(text: &str, rule: &str) -> Result<Vec<String>, String> {
    Ok(Node::page(text.into())
        .text(rule)?
        .lines()
        .map(str::to_owned)
        .collect())
}
pub(super) fn extract_elements(text: &str, rule: &str) -> Result<Vec<String>, String> {
    Ok(Node::page(text.into())
        .list(rule)?
        .iter()
        .map(Node::raw)
        .collect())
}

fn json_select(value: &Value, path: &str) -> Result<Vec<Value>, String> {
    if path.contains("..") {
        return Err(tr("此 JSON 路径暂不支持").into());
    }
    let path = path
        .trim()
        .trim_start_matches("@json:")
        .trim_start_matches('$')
        .trim_start_matches('.');
    if path.contains("..") || path.contains("?(") || path.contains("@") || path.contains("##") {
        return Err(tr("此 JSON 路径暂不支持").into());
    }
    if path.is_empty() {
        return Ok(vec![value.clone()]);
    }
    let normalized = path
        .replace("['", ".")
        .replace("']", "")
        .replace('[', ".")
        .replace(']', "");
    let mut values = vec![value.clone()];
    for key in normalized.split('.').filter(|v| !v.is_empty()) {
        values = values
            .into_iter()
            .flat_map(|value| {
                if key == "*" {
                    value.as_array().cloned().unwrap_or_default()
                } else if let Ok(index) = key.parse::<usize>() {
                    value.get(index).cloned().into_iter().collect()
                } else {
                    value.get(key).cloned().into_iter().collect()
                }
            })
            .collect();
    }
    Ok(values)
}
fn select<'a>(
    root: ElementRef<'a>,
    rule: &str,
    extract: Option<&str>,
) -> Result<Vec<ElementRef<'a>>, String> {
    static_rule(rule)?;
    let mut output = Vec::new();
    for alternative in rule.split("||") {
        let mut current = vec![root];
        let mut steps = alternative
            .trim()
            .trim_start_matches("@css:")
            .split('@')
            .filter(|s| !s.is_empty())
            .peekable();
        while let Some(step) = steps.next() {
            let (step, excluded) = step
                .rsplit_once('!')
                .map_or((step, None), |(s, n)| (s, n.parse::<usize>().ok()));
            let (step, index) = step
                .rsplit_once('.')
                .and_then(|(s, n)| n.parse::<isize>().ok().map(|i| (s, Some(i))))
                .unwrap_or((step, None));
            let css = if let Some(class) = step.strip_prefix("class.") {
                format!(".{class}")
            } else if let Some(id) = step.strip_prefix("id.") {
                format!("#{id}")
            } else {
                step.strip_prefix("tag.").unwrap_or(step).to_owned()
            };
            let legacy_text = css.strip_prefix("text.");
            // Jsoup's trailing :contains() filters the CSS matches before indexing.
            let contains = css
                .strip_suffix(')')
                .and_then(|s| s.rsplit_once(":contains("))
                .filter(|(selector, _)| legacy_text.is_none() && !selector.contains(','));
            let (selector_css, needle) = match contains {
                Some((selector, text)) => {
                    let text = text.trim();
                    let text = text
                        .strip_prefix('"')
                        .and_then(|v| v.strip_suffix('"'))
                        .or_else(|| text.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                        .unwrap_or(text);
                    (
                        if selector.is_empty() { "*" } else { selector },
                        Some(text.to_lowercase()),
                    )
                }
                None => (css.as_str(), None),
            };
            // Match the link itself before indexing. An ancestor can contain the
            // requested text but have a completely unrelated first href.
            let link_text =
                legacy_text.is_some() && extract == Some("href") && steps.peek().is_none();
            let raw_selector = match legacy_text {
                Some(_) if link_text => "a[href]",
                Some(_) => "*",
                None => selector_css,
            };
            // Jsoup permits an unquoted regex where CSS expects a word.
            // Keep valid CSS (including quoted ~= word selectors) unchanged.
            let unsupported = || format!("{}: {step}", tr("此选择规则暂不支持"));
            let mut attribute = None;
            let selector = match Selector::parse(raw_selector) {
                Ok(selector) => selector,
                Err(_) => {
                    let (prefix, filter) = raw_selector
                        .strip_suffix(']')
                        .and_then(|s| s.rsplit_once('['))
                        .ok_or_else(unsupported)?;
                    let (key, pattern) = filter.split_once("~=").ok_or_else(unsupported)?;
                    let key = key.trim().to_ascii_lowercase();
                    if prefix.contains(',')
                        || pattern.trim().is_empty()
                        || !key
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                    {
                        return Err(unsupported());
                    }
                    let selector =
                        Selector::parse(&format!("{prefix}[{key}]")).map_err(|_| unsupported())?;
                    let re = regex::RegexBuilder::new(pattern.trim())
                        .size_limit(1024 * 1024)
                        .build()
                        .map_err(|_| unsupported())?;
                    attribute = Some((key, re));
                    selector
                }
            };
            let matches_text = |e: &ElementRef<'_>| {
                if let Some((key, re)) = &attribute {
                    let Some(value) = e.value().attr(key.as_str()) else {
                        return false;
                    };
                    if !re.is_match(value)
                        && !(key == "style"
                            && re.is_match(&value.split_ascii_whitespace().collect::<String>()))
                    {
                        return false;
                    }
                }
                if let Some(text) = &needle {
                    return e
                        .text()
                        .collect::<String>()
                        .to_lowercase()
                        .contains(text.as_str());
                }
                legacy_text.is_none_or(|text| {
                    if link_text {
                        plain(*e).contains(text)
                    } else {
                        e.children()
                            .filter_map(|child| child.value().as_text())
                            .any(|t| t.contains(text))
                    }
                })
            };
            let mut next = Vec::new();
            for element in current {
                let mut selected: Vec<_> = element.select(&selector).filter(matches_text).collect();
                if selected.is_empty() && selector.matches(&element) && matches_text(&element) {
                    selected.push(element);
                }
                if let Some(index) = index {
                    let offset = if index < 0 {
                        selected.len().checked_add_signed(index)
                    } else {
                        Some(index as usize)
                    };
                    next.extend(offset.and_then(|i| selected.get(i)).copied());
                } else {
                    next.extend(
                        selected
                            .into_iter()
                            .enumerate()
                            .filter(|(i, _)| Some(*i) != excluded)
                            .map(|(_, e)| e),
                    );
                }
            }
            current = next;
        }
        output.extend(current);
    }
    Ok(output)
}
pub(super) fn plain(element: ElementRef<'_>) -> String {
    fn visit(element: ElementRef<'_>, result: &mut String) {
        for child in element.children() {
            if let Some(text) = child.value().as_text() {
                result.push_str(text);
            } else if let Some(element) = ElementRef::wrap(child) {
                let name = element.value().name();
                if matches!(name, "script" | "style" | "noscript") {
                    continue;
                }
                if matches!(name, "p" | "div" | "br" | "li" | "h1" | "h2") {
                    result.push('\n');
                }
                visit(element, result);
                if matches!(name, "p" | "div" | "li" | "h1" | "h2") {
                    result.push('\n');
                }
            }
        }
    }
    let mut result = String::new();
    visit(element, &mut result);
    result
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}
fn has_paragraph_markup(text: &str) -> bool {
    static BLOCK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)(?:<|&lt;|&#0*60;|&#x0*3c;)/?(?:p|br|div|li|h[12])(?:\s|/?>|/?&gt;|/?&#0*62;|/?&#x0*3e;)"
        ).unwrap()
    });
    (text.contains('<') || text.contains('&')) && BLOCK.is_match(text)
}

// JSON, scripts and escaped HTML can bypass the DOM text extractor.
// Do not parse ordinary novel text (or local TXT) as HTML.
pub(super) fn chapter_text(text: &str) -> Result<String, String> {
    let text = if has_paragraph_markup(text) {
        display_text(text)
    } else {
        text.to_owned()
    };
    if text.trim().is_empty() {
        return Err(tr("小说正文为空").into());
    }
    Ok(text)
}

pub(super) fn display_text(text: &str) -> String {
    let html = Html::parse_fragment(text);
    let text = plain(html.root_element());
    if has_paragraph_markup(&text) {
        plain(Html::parse_fragment(&text).root_element())
    } else {
        text
    }
}

pub(super) fn categories(source: &Value) -> Result<Vec<(String, String)>, String> {
    let mut entries = configured_categories(source)?;
    entries.retain(|(_, url)| !url.trim().is_empty());
    if entries.is_empty() {
        entries = discovery::categories(source);
    }
    if entries.is_empty() {
        return discovery::discover(source);
    }
    Ok(entries)
}
pub(super) fn inferred(spec: &str) -> bool {
    spec.starts_with("builtin:") || spec.starts_with("auto:")
}
mod discovery;
fn category_json(raw: &str) -> Result<Vec<Value>, String> {
    serde_json::from_str(raw).or_else(|error| {
        if !error.to_string().starts_with("trailing comma") {
            return Err(error.to_string());
        }
        let mut clean = String::with_capacity(raw.len());
        let (mut quoted, mut escaped) = (false, false);
        for (i, c) in raw.char_indices() {
            if escaped {
                escaped = false;
            } else if quoted && c == '\\' {
                escaped = true;
            } else if c == '"' {
                quoted = !quoted;
            } else if !quoted && c == ',' && raw[i + 1..].trim_start().starts_with([']', '}']) {
                continue;
            }
            clean.push(c);
        }
        serde_json::from_str(&clean).map_err(|e| e.to_string())
    })
}
fn configured_categories(source: &Value) -> Result<Vec<(String, String)>, String> {
    super::script::request(source, field(source, "bookSourceUrl"), "", 1);
    let raw = field(source, "exploreUrl");
    let dynamic = raw.trim().starts_with("@js:") || raw.trim().starts_with("<js>");
    let evaluated = if dynamic {
        let value = Node::page(String::new())
            .scripted(raw)?
            .ok_or("分类脚本为空")?;
        match value {
            Value::String(value) => value,
            other => other.to_string(),
        }
    } else {
        raw.to_owned()
    };
    let rule = evaluated.as_str();
    if rule.trim().starts_with('[') {
        let items = category_json(rule)?;
        Ok(items
            .iter()
            .filter(|v| !field(v, "url").is_empty())
            .map(|v| (field(v, "title").to_owned(), field(v, "url").to_owned()))
            .collect())
    } else {
        Ok(rule
            .lines()
            .filter_map(|line| line.split_once("::"))
            .map(|(name, url)| {
                (
                    name.trim().into(),
                    url.split("::").next().unwrap_or(url).trim().into(),
                )
            })
            .collect())
    }
}
fn listing_rules(source: &Value, search: bool) -> &Value {
    if search || field(&source["ruleExplore"], "bookList").trim().is_empty() {
        &source["ruleSearch"]
    } else {
        &source["ruleExplore"]
    }
}
pub(super) fn listing_support(source: &Value, search: bool) -> Result<(), String> {
    if !search
        && field(listing_rules(source, false), "bookList")
            .trim()
            .is_empty()
    {
        return Ok(());
    }
    if !field(source, "mainJs").trim().is_empty() {
        super::script::available()?;
    }
    let rules = listing_rules(source, search);
    if field(rules, "bookList").trim().is_empty() {
        return Err(tr("此源未提供对应的书籍列表规则").into());
    }
    for key in ["bookList", "bookUrl", "name"] {
        static_rule(field(rules, key))?;
    }
    Ok(())
}
fn cover(node: &Node, rules: &Value) -> String {
    let configured = node.url(field(rules, "coverUrl")).unwrap_or_default();
    if !configured.is_empty() {
        return configured;
    }
    if matches!(node, Node::Html(_)) {
        node.url("img@data-original||img@data-src||img@src")
            .unwrap_or_default()
    } else {
        String::new()
    }
}
pub(super) fn listing(
    source: &Value,
    spec: &str,
    search: bool,
    key: &str,
    page: usize,
) -> Result<Vec<Book>, String> {
    if !search && let Some(url) = spec.strip_prefix("auto:") {
        return discovery::auto_listing(source, url, page);
    }
    if !search && spec.starts_with("builtin:") {
        return discovery::listing(source, spec, page);
    }
    listing_support(source, search)?;
    let rules = listing_rules(source, search);
    let expanded;
    let spec = if !search {
        expanded = category_template(spec, page);
        &expanded
    } else {
        spec
    };
    read_page(
        source,
        spec,
        field(source, "bookSourceUrl"),
        key,
        page,
        |text, base, desktop| {
            let root = Node::page(text);
            let mut parsed = if !search && field(rules, "bookList").trim().is_empty() {
                Ok(Vec::new())
            } else {
                parse_listing(source, rules, &root, &base)
            };
            if !search {
                if let Ok(books) = &mut parsed {
                    books.retain(|book| !book.url.trim_end_matches('/').ends_with("/article/0"));
                    if books.is_empty() && jiujiu(&base) {
                        *books = jiujiu_listing(source, &root, &base)?;
                    }
                }
                if !parsed.as_ref().is_ok_and(|books| !books.is_empty())
                    && let Node::Html(html) = &root
                    && let Ok(url) = reqwest::Url::parse(&base)
                {
                    let fallback = discovery::auto_books(source, &url, html);
                    if !fallback.is_empty() {
                        return Ok(fallback);
                    }
                }
            }
            let books = parsed?;
            if desktop && books.is_empty() {
                return Err(String::new());
            }
            Ok(books)
        },
    )
}

fn jiujiu_listing(source: &Value, root: &Node, base: &str) -> Result<Vec<Book>, String> {
    let rules = serde_json::json!({
        "bookList":"div.listbg",
        "bookUrl":"span.title a@href",
        "name":"span.title a@text",
        "coverUrl":"a.img img@src",
        "author":"span.mainGreen a.0@text",
        "intro":"div.0@text"
    });
    parse_listing(source, &rules, root, base)
}

fn parse_listing(
    source: &Value,
    rules: &Value,
    root: &Node,
    base: &str,
) -> Result<Vec<Book>, String> {
    let mut seen = HashSet::new();
    let mut books = Vec::new();
    for node in root.list(field(rules, "bookList"))? {
        let url = node.url(field(rules, "bookUrl"))?;
        let title = book_title(&node.text(field(rules, "name"))?).to_owned();
        if url.is_empty() || title.is_empty() {
            continue;
        }
        let url = absolute(&base, &url)?;
        if !seen.insert(url.clone()) {
            continue;
        }
        // Optional metadata does not prevent an otherwise usable list from loading.
        let optional = |key| node.text(field(rules, key)).unwrap_or_default();
        let cover = cover(&node, rules);
        books.push(Book {
            title,
            url,
            source: field(source, "bookSourceUrl").into(),
            author: optional("author"),
            media: source["bookSourceType"].as_u64().unwrap_or(0) as u8,
            cover: if cover.is_empty() {
                cover
            } else {
                absolute(&base, &cover).unwrap_or_default()
            },
            intro: optional("intro"),
            kind: optional("kind"),
            latest: optional("lastChapter"),
            toc_url: String::new(),
        });
        if books.len() >= 500 {
            break;
        }
    }
    Ok(books)
}
pub(super) fn details(source: &Value, book: Book) -> Result<Book, String> {
    if public_pages::use_public(source, &book.url) {
        return public_pages::details(book);
    }
    if public_pages::fan_book(&book.url) {
        return rule_details(source, book.clone()).or_else(|_| public_pages::details(book));
    }
    rule_details(source, book)
}
// A broad title selector can also match section headings below the book name.
pub(super) fn book_title(value: &str) -> &str {
    value
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
}

fn rule_details(source: &Value, book: Book) -> Result<Book, String> {
    super::script::book(&book);
    read_page(
        source,
        &book.url,
        &book.url,
        "",
        1,
        |text, base, desktop| {
            let mut book = book.clone();
            let node = Node::page(text);
            let rules = &source["ruleBookInfo"];
            if !field(rules, "init").trim().is_empty() {
                node.text(field(rules, "init"))?;
            }
            let names = node.text(field(rules, "name")).unwrap_or_default();
            let title = book_title(&names);
            if !title.is_empty() {
                book.title = title.to_owned();
            }
            for (key, target) in [
                ("author", &mut book.author),
                ("intro", &mut book.intro),
                ("kind", &mut book.kind),
                ("lastChapter", &mut book.latest),
            ] {
                let value = node.text(field(rules, key)).unwrap_or_default();
                if !value.is_empty() {
                    *target = value;
                }
            }
            let cover = node.url(field(rules, "coverUrl")).unwrap_or_default();
            if !cover.is_empty() {
                book.cover = absolute(&base, &cover).unwrap_or_default();
            }
            let raw_toc = node.url(field(rules, "tocUrl"))?;
            let toc = page_address(&raw_toc);
            if desktop && toc.is_empty() && (!field(rules, "tocUrl").is_empty() || title.is_empty())
            {
                return Err(String::new());
            }
            book.toc_url = if let Some(directory) = jiujiu_directory(&base) {
                directory
            } else if toc.is_empty() {
                base
            } else {
                let target = absolute(&base, toc)?;
                jiujiu_directory(&target).unwrap_or(target)
            };
            Ok(book)
        },
    )
}
fn toc_key(raw: &str) -> String {
    chapter_key(raw.split('#').next().unwrap_or(raw))
}
// Some scripts enumerate the whole index relative to the initial book directory.
// Running them again with a page URL as base would append a second filename.
fn index_pages(base: &str, links: &str) -> Option<Vec<String>> {
    let mut pages = Vec::new();
    let mut seen = HashSet::new();
    for link in links.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let url = absolute(base, link).ok()?;
        let name = url.rsplit('/').next()?;
        name.strip_prefix("index_")?
            .strip_suffix(".html")?
            .parse::<usize>()
            .ok()?;
        if seen.insert(toc_key(&url)) {
            pages.push(url);
        }
    }
    (!pages.is_empty()).then_some(pages)
}
fn next_directory(
    base: &str,
    links: &str,
    visited: &HashSet<String>,
) -> Result<(Option<String>, bool), String> {
    let mut repeated = false;
    for link in links.lines().map(str::trim).filter(|v| !v.is_empty()) {
        if link.starts_with('#') || link.to_ascii_lowercase().starts_with("javascript:") {
            continue;
        }
        let url = absolute(base, link)?;
        if visited.contains(&toc_key(&url)) {
            repeated = true;
            continue;
        }
        return Ok((Some(url), false));
    }
    Ok((None, repeated))
}
pub(super) fn toc(
    source: &Value,
    book: &Book,
    cancel: &AtomicBool,
) -> Result<(Vec<Chapter>, bool), String> {
    toc_progress(source, book, cancel, |_| {})
}
pub(super) fn toc_progress(
    source: &Value,
    book: &Book,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<(Vec<Chapter>, bool), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err(tr("任务已取消").into());
    }
    if public_pages::use_public(source, &book.url) {
        return public_pages::toc(book).map(|items| (items, false));
    }
    match rule_toc(source, book, cancel, progress) {
        Err(_) if public_pages::fan_book(&book.url) && !cancel.load(Ordering::Relaxed) => {
            public_pages::toc(book).map(|items| (items, false))
        }
        other => other,
    }
}
fn restored_directory(book: &Book, rule: &str) -> Option<String> {
    let old = reqwest::Url::parse(&book.toc_url).ok()?;
    if !old.path().contains("//")
        || old.query().is_some()
        || old.origin() != reqwest::Url::parse(&book.url).ok()?.origin()
    {
        return None;
    }
    let (pattern, replacement) = rule.strip_prefix("{{baseUrl}}##")?.split_once("##")?;
    if replacement.contains("##") || !replacement.contains("$1_") {
        return None;
    }
    let path = replace_rule(&book.url, pattern, replacement, false).ok()?;
    let target = old.join(&path).ok()?;
    (target.origin() == old.origin()
        && !target.path().contains("//")
        && target.as_str() != book.url)
        .then(|| target.into())
}
// Only accept a full, consecutively numbered directory for the same book.
fn full_book_directory(base: &str, html: &str) -> Option<Vec<Chapter>> {
    let root = reqwest::Url::parse(base).ok()?;
    let doc = Html::parse_document(html);
    let mut chapters = Vec::new();
    let selector = Selector::parse(".fulldir ul.dirlist > li > a[href]").unwrap();
    for link in doc.select(&selector) {
        let expected = root.join(&format!("{}.html", chapters.len() + 1)).ok()?;
        let actual = root.join(link.value().attr("href")?).ok()?;
        let title = plain(link);
        if actual != expected || title.is_empty() || chapters.len() >= 20000 {
            return None;
        }
        chapters.push(Chapter {
            title,
            url: expected.into(),
            ..Default::default()
        });
    }
    (!chapters.is_empty()).then_some(chapters)
}

fn bqg_directory(root: &reqwest::Url, text: &str) -> Option<Vec<Chapter>> {
    let doc = Html::parse_document(text);
    let mut body = false;
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    for el in doc.select(&Selector::parse("#list dl > dt, #list dl > dd > a[href]").unwrap()) {
        let title = plain(el);
        if el.value().name() == "dt" {
            body = title.contains("正文");
            continue;
        }
        if !body || title.is_empty() {
            continue;
        }
        let link = root.join(el.value().attr("href")?).ok()?;
        if link.origin() != root.origin()
            || !link.path().starts_with(root.path())
            || !link.path().ends_with(".html")
        {
            return None;
        }
        if seen.insert(link.clone()) {
            items.push(Chapter {
                title,
                url: link.into(),
                ..Default::default()
            });
        }
        if items.len() > 20000 {
            return None;
        }
    }
    (!items.is_empty()).then_some(items)
}
fn rule_toc(
    source: &Value,
    book: &Book,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<(Vec<Chapter>, bool), String> {
    super::script::book(book);
    let rules = &source["ruleToc"];
    // This script loops through every page synchronously inside the JS time limit.
    let script = field(rules, "chapterList");
    if script == "-class.chapter@tag.li"
        && let Some(root) = reqwest::Url::parse(&book.url)
            .ok()
            .and_then(|u| bqg_book(&u))
    {
        let url = root.as_str();
        match read_page(&Value::Null, url, url, "", 1, |text, _, _| {
            if public_pages::purchase(url, &text) {
                return Err(tr(public_pages::LOCKED).into());
            }
            Ok(bqg_directory(&root, &text))
        }) {
            Ok(Some(items)) => return Ok((items, false)),
            Err(error) if public_pages::terminal(&error) => return Err(error),
            _ => {}
        }
    }
    if script == ".ptm-list-view-cell"
        && field(rules, "chapterUrl") == "a@href"
        && let Ok(root) = reqwest::Url::parse(&book.url)
        && root.query().is_none()
        && root.fragment().is_none()
        && let Some(id) = root
            .path()
            .strip_prefix("/book/")
            .and_then(|s| s.strip_suffix('/'))
        && !id.is_empty()
        && id.bytes().all(|b| b.is_ascii_digit())
        && root
            .join(&format!("/dir/{id}/"))
            .is_ok_and(|dir| dir.as_str() == book.toc_url)
    {
        let result = read_page(source, &book.url, &book.url, "", 1, |text, _, _| {
            if public_pages::purchase(&book.url, &text) {
                return Err(tr(public_pages::LOCKED).into());
            }
            Ok(full_book_directory(&book.url, &text))
        });
        match result {
            Ok(Some(chapters)) => return Ok((chapters, false)),
            Err(error) if public_pages::terminal(&error) => return Err(error),
            _ => {}
        }
    }
    let section_pages = script.contains("section-list fix ycxsid")
        && script.contains("java.ajax")
        && script.contains("tag.select@option")
        && script.contains("baseUrl.replace('/1/'")
        && book.toc_url == format!("{}1/", book.url);
    let native_rules = serde_json::json!({"chapterList":"ul.section-list.fix > li > a[href]","chapterName":"text","chapterUrl":"href","nextTocUrl":"select option@value"});
    let rules = if section_pages { &native_rules } else { rules };
    if field(rules, "chapterList").is_empty() {
        return Err(tr("此源未提供章节目录规则").into());
    }
    let mut url = if section_pages || book.toc_url.is_empty() {
        book.url.clone()
    } else {
        restored_directory(book, field(&source["ruleBookInfo"], "tocUrl"))
            .unwrap_or_else(|| book.toc_url.clone())
    };
    let mut visited = HashSet::new();
    let mut seen = HashSet::new();
    let mut chapters = Vec::new();
    if let Some(directory) = jiujiu_directory(&url).or_else(|| jiujiu_directory(&book.url)) {
        let (directory, found) = read_page(
            source,
            &directory,
            &directory,
            "",
            1,
            |text, base, desktop| {
                let mut chapters = Vec::new();
                let mut seen = HashSet::new();
                let directory = jiujiu_directory(&base).unwrap_or_else(|| directory.clone());
                let html = Html::parse_document(&text);
                for a in html.select(&Selector::parse("li a[href]").unwrap()) {
                    let Ok(link) = absolute(&base, a.value().attr("href").unwrap_or_default())
                    else {
                        continue;
                    };
                    let Some(number) = chapter_key(&link)
                        .strip_prefix(&chapter_key(&directory))
                        .and_then(|s| s.strip_suffix(".html"))
                        .and_then(|s| s.parse::<usize>().ok())
                    else {
                        continue;
                    };
                    let title = a.text().collect::<String>().trim().to_owned();
                    if number == 0
                        || title.is_empty()
                        || (number == 1 && matches!(title.as_str(), "内容简介" | "简介"))
                        || !seen.insert(link.clone())
                    {
                        continue;
                    }
                    chapters.push(Chapter {
                        title,
                        url: link,
                        ..Default::default()
                    });
                    if chapters.len() > 20000 {
                        return Err(tr("章节目录过大").into());
                    }
                }
                if desktop && chapters.is_empty() {
                    return Err(String::new());
                }
                Ok((directory, chapters))
            },
        )?;
        if !found.is_empty() {
            return Ok((found, false));
        }
        url = absolute(&directory, "1.html")?;
    }
    let list_rule = field(rules, "chapterList");
    let reverse = list_rule.starts_with('-');
    let list_rule = list_rule.strip_prefix('-').unwrap_or(list_rule);
    let options = section_pages || field(rules, "nextTocUrl").trim() == "option@value";
    let mut numeric_archive = false;
    let next_rule = field(rules, "nextTocUrl");
    let scripted_index = next_rule.contains("baseUrl")
        && next_rule.contains("index_${")
        && next_rule.contains(".push(");
    let mut pending = None::<std::vec::IntoIter<String>>;
    let page_limit = if options || scripted_index || next_rule.contains("下一页") {
        160
    } else {
        30
    };
    for page in 1..=page_limit {
        progress(page);
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("任务已取消").into());
        }
        visited.insert(toc_key(&url));
        let (entries, next, base) = read_page_with_retry(
            source,
            &url,
            &url,
            "",
            page,
            Some(cancel),
            |text, base, desktop| {
                let mut entries = Vec::new();
                let locks = public_pages::qq_locks(&base, &text);
                let node = Node::page(text);
                let mut items = node
                    .list(list_rule)
                    .map_err(|e| format!("chapterList · {e}"))?;
                if items.is_empty() && list_rule == ".chapter-list@li@a" && reverse && options {
                    items = node.list("ul.section-list.ycxsid > li > a[href]")?;
                    numeric_archive = !items.is_empty();
                }
                let titles = title_batch(&items, field(rules, "chapterName"))?;
                for (idx, item) in items.iter().enumerate() {
                    let title = if let Some(names) = &titles {
                        names[idx].clone()
                    } else {
                        item.text(field(rules, "chapterName"))
                            .map_err(|e| format!("chapterName · {e}"))?
                    };
                    let link = item
                        .url(field(rules, "chapterUrl"))
                        .map_err(|e| format!("chapterUrl · {e}"))?;
                    if title.is_empty() || link.is_empty() {
                        continue;
                    }
                    let url = absolute(&base, &link)?;
                    entries.push(Chapter {
                        title,
                        locked: locks.contains(&url),
                        url,
                        ..Default::default()
                    });
                }
                if desktop && entries.is_empty() {
                    if let Node::Html(html) = &node {
                        let doc = Html::parse_document(html);
                        let mut body = false;
                        for el in doc.select(
                            &Selector::parse(".listmain dl > dt, .listmain dl > dd > a[href]")
                                .unwrap(),
                        ) {
                            let title = plain(el);
                            if el.value().name() == "dt" {
                                body = title.contains("正文");
                                continue;
                            }
                            if body
                                && !title.is_empty()
                                && let Ok(url) =
                                    absolute(&base, el.value().attr("href").unwrap_or_default())
                            {
                                entries.push(Chapter {
                                    title,
                                    locked: locks.contains(&url),
                                    url,
                                    ..Default::default()
                                });
                            }
                        }
                        if !entries.is_empty() {
                            return Ok((entries, String::new(), base));
                        }
                    }
                    return Err(String::new());
                }
                let next = if pending.is_some() {
                    String::new()
                } else if section_pages && page == 1 {
                    book.toc_url.clone()
                } else {
                    node.text(field(rules, "nextTocUrl"))
                        .map_err(|e| format!("nextTocUrl · {e}"))?
                };
                Ok((entries, next, base))
            },
        )?;
        for entry in entries {
            if seen.insert(chapter_key(&entry.url)) {
                chapters.push(entry);
            }
            if chapters.len() > 20000 {
                return Err(tr("章节目录过大").into());
            }
        }
        visited.insert(toc_key(&base));
        let exhausted_options = options
            && next
                .lines()
                .any(|link| absolute(&base, link).is_ok_and(|url| toc_key(&url) == toc_key(&base)));
        if scripted_index && pending.is_none() {
            pending = index_pages(&base, &next).map(Vec::into_iter);
        }
        let (next, repeated) = if let Some(queue) = pending.as_mut() {
            (queue.find(|link| !visited.contains(&toc_key(link))), false)
        } else {
            next_directory(&base, &next, &visited)?
        };
        let Some(next) = next else {
            return if chapters.is_empty() {
                Err(tr("未解析到章节目录").into())
            } else {
                // Descending archives can repeat both the newest and oldest links on every page.
                let archive_id = |chapter: &Chapter| {
                    chapter
                        .url
                        .rsplit_once(if section_pages { "/" } else { "/all_" })?
                        .1
                        .strip_suffix(".html")?
                        .parse::<u64>()
                        .ok()
                };
                if (section_pages || numeric_archive)
                    && chapters.iter().all(|chapter| archive_id(chapter).is_some())
                {
                    chapters.sort_by_key(archive_id);
                } else if reverse {
                    chapters.reverse();
                }

                Ok((chapters, repeated && !exhausted_options))
            };
        };
        url = next;
    }
    Err(tr("目录分页超过本轮读取上限").into())
}
pub(super) fn content(
    source: &Value,
    chapter: &Chapter,
    next_chapter: Option<&str>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err(tr("任务已取消").into());
    }
    if chapter.locked {
        return Err(tr(public_pages::LOCKED).into());
    }
    if public_pages::fan_chapter(&chapter.url) {
        return public_pages::content(&chapter.url);
    }
    if public_pages::use_public(source, &chapter.url) {
        if let Some((_, id)) = chapter.url.split_once('#') {
            if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
                return public_pages::content(&format!("https://fanqienovel.com/reader/{id}"));
            }
        }
    }
    let rules = &source["ruleContent"];
    if !field(rules, "webJs").trim().is_empty() || !field(rules, "sourceRegex").trim().is_empty() {
        return Err(tr("此正文规则需要网页脚本或预处理，当前暂不支持").into());
    }
    if field(rules, "content").is_empty() {
        return Err(tr("此源未提供正文规则").into());
    }
    let mut url = chapter.url.clone();
    let mut visited = HashSet::new();
    let mut output = String::new();
    for page in 1..=20 {
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("任务已取消").into());
        }
        if !visited.insert(url.clone()) {
            return Err(tr("正文分页出现循环").into());
        }
        let (content, next, base) =
            read_page(source, &url, &url, "", page, |text, base, desktop| {
                if public_pages::purchase(&base, &text) {
                    return Err(tr(public_pages::LOCKED).into());
                }
                let node = Node::page(text);
                let content = if base.starts_with("https://www.bqg6.xyz/")
                    && field(rules, "content") == "div.text@html"
                {
                    node.text("#content@html||div.text@html")?
                } else if jiujiu(&base) && base.contains("/read/") {
                    let desktop = node.text("#view_content_txt@html")?;
                    if desktop.is_empty() {
                        node.text(field(rules, "content"))
                            .map_err(|e| format!("content · {e}"))?
                    } else {
                        desktop
                    }
                } else {
                    node.text(field(rules, "content"))
                        .map_err(|e| format!("content · {e}"))?
                };
                let content = if desktop && content.is_empty() {
                    node.text("div#content.showtxt@html")?
                } else {
                    content
                };
                if content.is_empty() {
                    return Err(tr("未解析到正文，可能需要登录或规则已失效").into());
                }
                let next = node
                    .url(field(rules, "nextContentUrl"))
                    .map_err(|e| format!("nextContentUrl · {e}"))?;
                Ok((content, next, base))
            })?;
        output.push_str(&content);
        output.push('\n');
        if output.len() > 2 * 1024 * 1024 {
            return Err(tr("章节正文过大").into());
        }
        if next.is_empty()
            || next_chapter.is_some_and(|chapter| {
                absolute(&base, &next).is_ok_and(|next| chapter_key(&next) == chapter_key(chapter))
            })
        {
            let replacement = field(rules, "replaceRegex");
            if !replacement.is_empty() {
                static_rule(replacement)?;
                let parts: Vec<_> = replacement.trim_start_matches("##").split("##").collect();
                output = replace_rule(
                    &output,
                    parts[0],
                    parts.get(1).copied().unwrap_or(""),
                    false,
                )?;
            }
            if output.trim().is_empty() {
                return Err(tr("净化后正文为空").into());
            }
            return chapter_text(&output);
        }
        url = absolute(&base, &next)?;
    }
    Err(tr("正文分页超过本轮读取上限").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bqg_full_directory_uses_body_order() {
        let url = category_web_url("https://m.bqg6.xyz/info-137962/", "").unwrap();
        assert_eq!(url, "https://www.bqg6.xyz/137_137962/");
        let items=bqg_directory(&reqwest::Url::parse(&url).unwrap(),r#"<div id="list"><dl><dt>最新</dt><dd><a href="2.html">末章</a></dd><dt>正文</dt><dd><a href="1.html">序章</a></dd><dd><a href="2.html">末章</a></dd></dl></div>"#).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "序章");
    }
    #[test]
    fn desktop_directory_keeps_mobile_chapters_and_rejects_gaps() {
        let root = "http://m.bbiquge8.net/book/70105/";
        let html = r#"<a href="/book/70105/99.html">最新</a><div class="card fulldir"><ul class="dirlist"><li class="hide"><a href="/book/70105/1.html">序章</a></li><li><a href="/book/70105/2.html">第一章</a></li></ul></div>"#;
        let chapters = full_book_directory(root, html).unwrap();
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].url, format!("{root}1.html"));
        assert!(full_book_directory(root, &html.replace("2.html", "3.html")).is_none());
        assert!(full_book_directory(root, &html.replace("70105", "70106")).is_none());
    }
    #[test]
    fn catalog_rule_compatibility() {
        let base = "http://www.8biquge.com/0/955/";
        assert_eq!(
            index_pages(base, "index_1.html\nindex_2.html\nindex_1.html").unwrap(),
            vec![format!("{base}index_1.html"), format!("{base}index_2.html")]
        );
        assert!(index_pages(base, "index_1.htmlindex_1.html").is_none());
        let book = Book {
            url: "https://www.95ks.org/aikan/120359.html".into(),
            toc_url: "https://www.95ks.org/yuedu//desc.html".into(),
            ..Default::default()
        };
        assert_eq!(
            restored_directory(
                &book,
                r"{{baseUrl}}##.*\/(\d+)\.html##/yuedu/$1_1/desc.html"
            )
            .as_deref(),
            Some("https://www.95ks.org/yuedu/120359_1/desc.html")
        );
        assert_eq!(
            replace_rule(
                "https://www.95ks.org/book/123.html",
                r".*/(\d+)\.html",
                "/yuedu/$1_1/desc.html",
                false
            )
            .unwrap(),
            "/yuedu/123_1/desc.html"
        );
        let node=Node::Html(r#"<div class="book_last"><a>最新</a></div><div class="book_last"><a>第一章</a></div><li>状态：连载</li>"#.into());
        assert_eq!(
            node.list(".book_last.-1@a").unwrap()[0]
                .text("text")
                .unwrap(),
            "第一章"
        );
        assert_eq!(node.text("text.状态@text").unwrap(), "状态：连载");
        assert_eq!(page_address(",{'webView': true}"), "");
        let source = serde_json::json!({"bookSourceUrl":"http://m.example.org"});
        let sibling = |url: &str| mobile_sibling(&source, &reqwest::Url::parse(url).unwrap());
        assert_eq!(
            sibling("http://www.example.org/book").unwrap().as_str(),
            "http://m.example.org/book"
        );
        assert!(sibling("http://www.other.org/book").is_none());
        assert!(sibling("http://www.example.org/book?sign=123").is_none());
        assert_eq!(
            script_tail("result.replace('##','')\n##a##b"),
            ("result.replace('##','')", "##a##b")
        );
        assert_eq!(
            Node::Html("<a href=\"/chapter/123/0/\">书</a>".into())
                .text(r###"##href="/chapter/(\d+)/0/"##/book/$1/###"###)
                .unwrap(),
            "/book/123/"
        );
    }
    #[test]
    fn webview_suffixes_and_catalog_backlinks() {
        let base = "https://m.example.com/1.html";
        for suffix in [
            r#",{"webView": true}"#,
            ",%7B%22webView%22:%20true%7D",
            ",%7B'webView':%20true%7D",
        ] {
            let url = format!("{base}{suffix}");
            assert_eq!(page_address(&url), base);
            assert_eq!(absolute(base, &url).unwrap(), base);
        }
        let mixed = r#"/1.html,{"webView":true,"method":"POST"}"#;
        assert_eq!(page_address(mixed), mixed);
        let seen = HashSet::from([toc_key(base)]);
        assert_eq!(
            next_directory(base, "https://www.example.com/1.html#toc", &seen).unwrap(),
            (None, true)
        );
        assert_eq!(
            next_directory(base, "/1.html\n/2.html", &seen).unwrap(),
            (Some("https://m.example.com/2.html".to_owned()), false)
        );
        assert_eq!(next_directory(base, "#", &seen).unwrap(), (None, false));
    }
    #[test]
    fn xxsy_directory_attribute_before_index() {
        let page=Node::page(r#"<ul><li style="width:50%;">skip</li><li style="width: 100%;"><a href="/1">one</a></li><li style="color:red;width:100%;">two</li><li class="a b">css</li></ul>"#.into());
        assert_eq!(page.list("li[style~=width:100%;]").unwrap().len(), 2);
        assert_eq!(page.url("li[style~=width:100%;].0@a@href").unwrap(), "/1");
        assert_eq!(page.text(r#"li[class~="b"]@text"#).unwrap(), "css");
    }
    #[test]
    fn desktop_request_only_changes_public_mobile_host() {
        let client = client().unwrap();
        let raw = "https://m.zongheng.com/book/123.html?q=m.site";
        let target = "https://www.zongheng.com/book/123.html?q=m.site";
        let get = client.get(raw).build().unwrap();
        assert_eq!(desktop_url(&get).unwrap().as_str(), target);
        assert_eq!(get.url().as_str(), raw);
        assert_eq!(chapter_key(raw), chapter_key(target));
        assert_ne!(
            chapter_key(raw),
            chapter_key("https://www.zongheng.com/book/124.html")
        );
        for request in [
            client.post(raw),
            client.get(target),
            client.get("https://am.example.org/"),
            client.get(raw).header("Cookie", "a=b"),
            client.get("https://m.example.org/?token=abc"),
        ] {
            assert!(desktop_url(&request.build().unwrap()).is_none());
        }
    }
    #[test]
    fn gzip_before_charset_and_bounded_expansion() {
        use std::io::Write;
        let (gbk, _, _) = encoding_rs::GBK.encode("小说目录");
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&gbk).unwrap();
        let compressed = encoder.finish().unwrap();
        assert!(unpack_response(compressed.clone(), 3).is_err());
        assert!(unpack_response(compressed[..compressed.len() - 4].to_vec(), 64).is_err());
        let data = unpack_response(compressed, 64).unwrap();
        assert_eq!(data.as_slice(), gbk.as_ref());
        assert_eq!(
            decode_response(&data, "text/html; Charset = 'GBK'").unwrap(),
            "小说目录"
        );
        let html = [b"<meta charset=gb2312>".as_slice(), &data].concat();
        assert_eq!(
            decode_response(&html, "text/html").unwrap(),
            "<meta charset=gb2312>小说目录"
        );
        assert_eq!(unpack_response(data.clone(), 64).unwrap(), data);
    }
    #[test]
    fn metadata_templates_apply_trailing_replacement_only() {
        let node = Node::page("<b>分类12</b>".into());
        assert_eq!(node.text(r"{{@@b@text}}##(\d+)").unwrap(), "分类");
        assert_eq!(
            node.text(r"{{@@b@text##分类}}##(\d+)##第$1").unwrap(),
            "第12"
        );
    }
    #[test]
    fn online_paragraph_markup_is_normalized_after_extraction() {
        let raw =
            r#"<p>开头<b>加粗</b></p><P class="body">第二段<br/>换行</P><script>忽略</script>"#;
        assert_eq!(chapter_text(raw).unwrap(), "开头加粗\n第二段\n换行");
        assert_eq!(
            chapter_text("&lt;p&gt;甲&lt;/p&gt;&lt;p&gt;乙&lt;/p&gt;").unwrap(),
            "甲\n乙"
        );
        assert_eq!(
            chapter_text("a < b && c > d\n<人物>").unwrap(),
            "a < b && c > d\n<人物>"
        );
        assert!(chapter_text("<p>&nbsp;</p>").is_err());
    }
    #[test]
    fn java_style_regex_falls_back_to_node_when_available() {
        if super::super::script::available().is_ok() {
            assert_eq!(
                replace_rule("书名（完结）", r"\（.*|\(.*", "", false).unwrap(),
                "书名"
            );
            assert_eq!(
                replace_rule("id=42", r"(?<=id=)(\d+)", "$1.txt", true).unwrap(),
                "42.txt"
            );
        }
    }
    #[test]
    fn invalid_utf8_header_falls_back_to_gbk_without_lossy_characters() {
        let (bytes, _, errors) = encoding_rs::GBK.encode("测试正文");
        assert!(!errors);
        assert_eq!(
            decode_with_charset(&bytes, Some(encoding_rs::UTF_8)).unwrap(),
            "测试正文"
        );
        assert_eq!(decode("中文🙂".as_bytes()).unwrap(), "中文🙂");
        let (bytes, _, errors) = encoding_rs::GB18030.encode("𠀀章节");
        assert!(!errors);
        assert_eq!(decode(&bytes).unwrap(), "𠀀章节");
    }
    #[test]
    fn book_title_ignores_other_panel_headings() {
        let node=Node::page(r#"<article class="panel"><h3>《灭世反派假装我娘亲》</h3><h3>内容简介</h3><h3>下载与说明</h3></article>"#.into());
        let names = node.text("article.panel h3@text##《|》").unwrap();
        assert_eq!(book_title(&names), "灭世反派假装我娘亲");
    }
    #[test]
    fn contains_filters_css_before_indexing() {
        let node=Node::page(r#"<div class="kv"><p>作者：甲</p><p>分类：玄幻</p></div><a href="/d">下载</a><a href="/r">在线<b>阅读</b>全文</a>"#.into());
        assert_eq!(node.url("a:contains(在线阅读)@href").unwrap(), "/r");
        assert_eq!(
            node.text(".kv p:contains(分类)@text##.*：").unwrap(),
            "玄幻"
        );
        assert_eq!(node.url("a:contains('在线阅读').0@href").unwrap(), "/r");
        assert!(node.list("p:contains(在线阅读)").unwrap().is_empty());
    }
    #[test]
    fn jiujiu_category_cards_and_browser_links() {
        let base = "https://m.ijjxsxzw.com/";
        assert_eq!(
            category_web_url(base, "/txt/toplist-p_{{page - 1}}.html").unwrap(),
            "https://www.ijjxsxzw.com/txt/toplist-p_0.html"
        );
        assert_eq!(
            category_web_url(base, "/txt/x/index_{{page}}.html").unwrap(),
            "https://www.ijjxsxzw.com/txt/x/index_1.html"
        );
        assert_eq!(
            category_web_url(base, "@js:build()").unwrap(),
            "https://www.ijjxsxzw.com/"
        );
        assert_eq!(
            category_web_url(base, "javascript:alert(1)").unwrap(),
            "https://www.ijjxsxzw.com/"
        );
        let root=Node::page(r#"<div class="listbg"><a class="img"><img src="/a.jpg"></a><span class="title"><a href="/txt/42.html">书名</a></span><div>简介</div><span class="mainGreen"><a>作者</a><a>上传者</a></span></div>"#.into());
        let books = jiujiu_listing(&Value::Null, &root, base).unwrap();
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].author, "作者");
        assert_eq!(books[0].title, "书名");
        assert_eq!(books[0].url, "https://m.ijjxsxzw.com/txt/42.html");
    }
    #[test]
    fn jiujiu_legacy_toc_and_download_routes() {
        let old = "https://m.ijjxsxzw.com/read/74261/1.html,%7B'webView':%20true%7D";
        assert_eq!(
            jiujiu_directory(old).as_deref(),
            Some("https://m.ijjxsxzw.com/read/74261/")
        );
        for host in ["m.ijjxsxzw.com", "www.ijjxsxzw.com", "ijjxsxzw.com"] {
            let url = format!("https://{host}/txt/74261.html");
            assert_eq!(
                download_page(&url).as_deref(),
                Some("https://www.ijjxsxzw.com/txt/dl-74261.html")
            );
            assert_eq!(
                jiujiu_directory(&url),
                Some(format!("https://{host}/read/74261/"))
            );
        }
        let base = "https://m.jjjxsw.com/txt/72677.html";
        let old = absolute(base, "/read/72677/1.html,{'webView': true}").unwrap();
        assert_eq!(
            jiujiu_directory(&old).as_deref(),
            Some("https://m.jjjxsw.com/read/72677/")
        );
        assert!(jiujiu_directory("https://example.org/read/72677/1.html").is_none());
        let html = r#"<a href="/e/DownSys/doaction.php?pathid=0">A</a><a href="/e/DownSys/doaction.php?pathid=1">B</a>"#;
        assert_eq!(
            download_links(&Value::Null, html.into(), base, false)
                .unwrap()
                .len(),
            2
        );
    }
    #[test]
    fn page_choice_urls_and_html_intro() {
        assert_eq!(
            page_choices("/search.php?q=abc<,&p=2>", 1),
            "/search.php?q=abc"
        );
        assert_eq!(
            page_choices("/search.php?q=abc<,&p=2>", 2),
            "/search.php?q=abc&p=2"
        );
        assert_eq!(page_choices("/list1/<,2.html>", 1), "/list1/");
        assert_eq!(
            display_text("<br>第一段<br/>第二段&nbsp;说明"),
            "第一段\n第二段\u{a0}说明"
        );
    }
    #[test]
    fn missing_page_link_does_not_follow_the_site_icon_or_next_chapter() {
        let node = Node::page(
            "<link rel='icon' href='/favicon.ico'><div class='text'>章节正文</div>\
             <a href='/book/2'>下一章</a>"
                .into(),
        );
        assert_eq!(node.text(".text@html").unwrap(), "章节正文");
        assert_eq!(node.url("text.下一页@href").unwrap(), "");
        assert!(node.list("text.下一页").unwrap().is_empty());
        assert_eq!(node.list("a").unwrap()[0].url("href").unwrap(), "/book/2");
    }
    #[test]
    fn pagination_matches_link_labels_before_applying_indices() {
        let node = Node::page(
            "<link rel='icon' href='/favicon.ico'><div>下一页\
             <a href='/prev'>上一页<script>let label = '下一页'</script></a>\
             <a id='pt_next' href='/p2'><span>下一页</span></a>\
             <a href='/p3'>下一页</a></div>"
                .into(),
        );
        assert_eq!(node.url("text.下一页@href").unwrap(), "/p2");
        assert_eq!(node.url("id.pt_next@text.下一页@href").unwrap(), "/p2");
        assert_eq!(node.url("text.下一页.1@href").unwrap(), "/p3");
        assert_eq!(node.url("text.下一页!0@href").unwrap(), "/p3");
        assert_eq!(
            node.url("text.下一頁@href||text.下一页@href").unwrap(),
            "/p2"
        );
    }
    #[test]
    fn multiple_link_attributes_never_concatenate_into_one_url() {
        let node = Node::page(
            "<div><a href='/novel/117465.htm'>封面</a><a href='/novel/117465.htm'>书名</a></div>"
                .into(),
        );
        assert_eq!(
            absolute("https://m.u9mm.com/sort/4_1/", &node.url("a@href").unwrap()).unwrap(),
            "https://m.u9mm.com/novel/117465.htm"
        );
        assert!(absolute("https://m.u9mm.com/", &node.text("a@href").unwrap()).is_err());
        assert_eq!(
            absolute(
                "http://www.sfwx.com/search.php?q=test&p=1",
                &Node::page(
                    "<a href='/0/1317/'>书</a><a href='/0/1317/1628770.html'>章节</a>".into()
                )
                .url("a@href")
                .unwrap()
            )
            .unwrap(),
            "http://www.sfwx.com/0/1317/"
        );
    }
    #[test]
    fn extracted_match_does_not_preserve_old_url_prefix() {
        let node = Node::page("<a class='title' href='/book/160389'>Book</a>".into());
        assert_eq!(
            node.text(r"a.title@href##\d+##https://www.heiyan.com/chapter/$0/##")
                .unwrap(),
            "https://www.heiyan.com/chapter/160389/"
        );
        assert_eq!(
            node.text(r"a.title@href##\d+##https://b.heiyanimg.com/book/$0.jpg##")
                .unwrap(),
            "https://b.heiyanimg.com/book/160389.jpg"
        );
    }
    #[test]
    fn ordinary_regex_replacement_preserves_surrounding_text() {
        let node = Node::page("<a href='/book/123'>Book</a>".into());
        assert_eq!(node.text(r"a@href##\d+##456").unwrap(), "/book/456");
        assert_eq!(node.text(r"a@href##nomatch##$0##").unwrap(), "");
    }
    #[test]
    fn empty_discovery_rules_fall_back_to_search_rules() {
        let source = serde_json::json!({"ruleExplore":[],"ruleSearch":{"bookList":".books@li","name":"a@text","bookUrl":"a@href"}});
        assert!(listing_support(&source, false).is_ok());
        assert_eq!(listing_rules(&source, false)["bookList"], ".books@li");
    }
    #[test]
    fn scripted_listing_uses_available_node_without_network() {
        let source = serde_json::json!({"bookSourceUrl":"https://example.org","ruleExplore":{"bookList":"@js:java.getElements('li')","name":"a@text","bookUrl":"a@href"}});
        let available = super::super::script::available().is_ok();
        assert_eq!(listing_support(&source, false).is_ok(), available);
        if available {
            super::super::script::request(&source, "https://example.org/books/", "", 1);
            let node = Node::page(
                "<ul><li><a href='/one'>First</a></li><li><a href='/two'>Second</a></li></ul>"
                    .into(),
            );
            let items = node.list("@js:java.getElements('li')").unwrap();
            assert_eq!(items.len(), 2);
            assert_eq!(items[1].url("a@href").unwrap(), "/two");
            assert_eq!(
                node.text("@js:java.getString('li.0@a@text')").unwrap(),
                "First"
            );
        }
    }
    #[test]
    fn list_item_image_is_used_without_cover_rule() {
        let node = Node::page(
            "<li><img data-original='/cover.jpg' src='/placeholder.png'><a>Book</a></li>".into(),
        );
        assert_eq!(cover(&node, &serde_json::json!({})), "/cover.jpg");
    }
    #[test]
    fn static_html_rules_and_index_fallback() {
        let node=Node::page("<ul class='books'><li><a href='/one'>First</a><span>Alice</span></li><li><a href='/two'>Second</a><span>Bob</span></li></ul>".into());
        let list = node.list("class.books@li").unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].text("a@href").unwrap(), "/one");
        assert_eq!(list[1].text(".missing@text||a@text").unwrap(), "Second");
        assert_eq!(node.text("li.1@span@text").unwrap(), "Bob");
    }
    #[test]
    fn body_preserves_blocks_and_drops_scripts() {
        let node = Node::page(
            "<div id='body'><p>第一段<br>第二行</p><script>bad()</script><p>末段</p></div>".into(),
        );
        assert_eq!(node.text("#body@html").unwrap(), "第一段\n第二行\n末段");
    }
    #[test]
    fn json_lists_and_fields() {
        let node = Node::page(
            r#"{"data":{"books":[{"name":"One","url":"/1"},{"name":"Two","url":"/2"}]}}"#.into(),
        );
        let list = node.list("$.data.books[*]").unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].text("$.name").unwrap(), "Two");
    }
    #[test]
    fn xpath_works_without_node_and_unsupported_json_fails() {
        let node = Node::page("<p>Hello</p>".into());
        assert_eq!(node.list("//p").unwrap().len(), 1);
        assert_eq!(node.text("@XPath://p/text()").unwrap(), "Hello");
        assert!(Node::Json(serde_json::json!({})).text("$..name").is_err());
    }
    #[test]
    fn static_categories_skip_layout_headings() {
        let source = serde_json::json!({"exploreUrl":"[{\"title\":\"Heading\",\"url\":null},{\"title\":\"Rank\",\"url\":\"/rank/{{page}}\"}]"});
        assert_eq!(
            categories(&source).unwrap(),
            vec![("Rank".into(), "/rank/{{page}}".into())]
        );
        assert!(categories(&serde_json::json!({"exploreUrl":"@js:build()"})).is_err());
    }
}
