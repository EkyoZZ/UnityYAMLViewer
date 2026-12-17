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
    #[serde(default)]
    pub fetched_url: String,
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
mod certificates;
pub(super) fn source_client(source: &Value) -> Result<reqwest::blocking::Client, String> {
    certificates::builder(source)?.build().map_err(|e| e.to_string())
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
fn qimao_header_error(error: &reqwest::Error, request: &reqwest::blocking::Request) -> bool {
    if !matches!(request.url().domain(), Some("qimao.com" | "www.qimao.com" | "m.qimao.com"))
        || request.method() != reqwest::Method::GET || request.body().is_some() { return false; }
    let mut cause: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(error) = cause {
        if error.to_string().contains("invalid HTTP header parsed") { return true; }
        cause = error.source();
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
pub(super) fn site_homepage(source: &str, mode: u8) -> Option<String> {
    let mut url = reqwest::Url::parse(source).ok()?;
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() { return None; }
    if (1..=3).contains(&mode) {
        url = public_hosts(&serde_json::json!({"bookSourceUrl":source}), &url)?.get((mode - 1) as usize)?.clone();
    }
    Some(url.into())
}
pub(super) fn clear_source_navigation(source: &str) { discovery::clear_navigation(source); }
pub(super) fn category_address_for_route(source: &str, name: &str, spec: &str, mode: u8) -> Option<String> {
    if !supports_route_switch(source) { return category_address(source, name, spec); }
    if (1..=3).contains(&mode) { return discovery::resolved_category_for_route(source, name, mode); }
    category_address(source, name, spec)
}
pub(super) fn category_address(source: &str, name: &str, spec: &str) -> Option<String> {
    discovery::resolved_category(source, name).or_else(|| {
        (spec.starts_with("auto:") || spec.starts_with("builtin:")).then(|| category_target(source, spec)).flatten()
    })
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
    let client = source_client(source)?;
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
fn checked_page(
    response: reqwest::blocking::Response,
) -> Result<reqwest::blocking::Response, String> {
    if response
        .headers()
        .get("cf-mitigated")
        .is_some_and(|h| h == "challenge")
    {
        return Err(format!(
            "{} (HTTP {})",
            tr("网站要求浏览器验证，请使用「网页浏览」查看"),
            response.status().as_u16()
        ));
    }
    response.error_for_status().map_err(request_error)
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
        .map_err(request_error)
        .and_then(checked_page)?;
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
fn public_header_name(name: &str) -> bool {
    matches!(
        name,
        "accept" | "accept-language" | "accept-encoding" | "user-agent" | "cache-control"
    )
}
// Only try a sibling host for public page requests. Keep downloads and signed requests intact.
fn page_hosts(source: &Value, request: &reqwest::blocking::Request) -> Option<[reqwest::Url; 3]> {
    if request.method() != reqwest::Method::GET
        || request.body().is_some()
        || request
            .headers()
            .keys()
            .any(|key| !public_header_name(key.as_str()) && !route_context_header(key.as_str()))
    {
        return None;
    }
    public_hosts(source, request.url())
}
// These describe the originating browser/app, rather than authorizing a user.
// They must not be forwarded to a sibling host or desktop browser route.
fn route_context_header(name: &str) -> bool {
    matches!(name, "origin" | "referer" | "x-requested-with" | "sec-ch-ua-platform"
        | "sec-ch-ua" | "sec-ch-ua-mobile")
}
fn route_request(original: &reqwest::blocking::Request, target: &reqwest::Url, desktop: bool) -> Option<reqwest::blocking::Request> {
    let mut request = original.try_clone()?;
    if desktop || original.url().origin() != target.origin() {
        let remove: Vec<_> = request.headers().keys().filter(|key| route_context_header(key.as_str())).cloned().collect();
        for name in remove { request.headers_mut().remove(name); }
    }
    *request.url_mut() = target.clone();
    if desktop {
        request.headers_mut().insert(reqwest::header::USER_AGENT, reqwest::header::HeaderValue::from_static(DESKTOP_AGENT));
    } else if request.headers().get(reqwest::header::USER_AGENT).is_none_or(|value| value == "UnityYAMLViewer/reading") {
        request.headers_mut().insert(reqwest::header::USER_AGENT, reqwest::header::HeaderValue::from_static(MOBILE_AGENT));
    }
    Some(request)
}
fn desktop_host(mut url: reqwest::Url) -> Option<reqwest::Url> {
    let domain = url.domain()?.strip_prefix("m.")?;
    if !switchable_domain(domain)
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
fn switchable_domain(domain: &str) -> bool {
    let labels: Vec<_> = domain.split('.').collect();
    let common_suffix = |a: &str, b: &str| b.len() == 2 && matches!(a, "com" | "net" | "org" | "gov" | "edu" | "ac" | "co");
    match labels.as_slice() {
        [a, b] => !a.is_empty() && !b.is_empty() && !common_suffix(a, b),
        [a, b, c] => !a.is_empty() && common_suffix(b, c),
        _ => false,
    }
}
pub(super) fn supports_route_switch(source: &str) -> bool {
    reqwest::Url::parse(source).ok().and_then(|url| {
        let host = url.domain()?;
        let domain = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(host);
        Some(switchable_domain(domain))
    }).unwrap_or(false)
}

const DESKTOP_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) UnityYAMLViewer/reading";
const MOBILE_AGENT: &str = "Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36 Chrome/120.0 Mobile Safari/537.36 UnityYAMLViewer/reading";

fn desktop_hosts(mobile: &reqwest::Url) -> Option<[reqwest::Url; 2]> {
    let www = desktop_host(mobile.clone())?;
    let mut bare = mobile.clone();
    bare.set_host(Some(mobile.domain()?.strip_prefix("m.")?))
        .ok()?;
    Some([www, bare])
}

fn public_hosts(source: &Value, url: &reqwest::Url) -> Option<[reqwest::Url; 3]> {
    let mobile = mobile_sibling(source, url).or_else(|| {
        let origin = reqwest::Url::parse(field(source, "bookSourceUrl")).ok()?;
        if !matches!(url.scheme(), "http" | "https") || !matches!(origin.scheme(), "http" | "https")
            || url.port() != origin.port()
            || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        let host = origin.domain()?;
        let domain = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(host);
        if !switchable_domain(domain) { return None; }
        let mut mobile = url.clone();
        mobile.set_host(Some(&format!("m.{domain}"))).ok()?;
        let candidates = desktop_hosts(&mobile)?;
        (url.origin() == origin.origin() || candidates.contains(url)
            || url.domain() == mobile.domain()).then_some(mobile)
    }).unwrap_or_else(|| url.clone());
    let [www, bare] = desktop_hosts(&mobile)?;
    Some([www, bare, mobile])
}
fn route_indices(source: &Value, automatic: Vec<usize>) -> Vec<usize> {
    match super::script::source_route(source) {
        1..=3 => vec![(super::script::source_route(source) - 1) as usize],
        _ => automatic,
    }
}
fn restrict_redirects(builder: reqwest::blocking::ClientBuilder, source: &Value) -> reqwest::blocking::ClientBuilder {
    let mode = super::script::source_route(source);
    let host = reqwest::Url::parse(field(source, "bookSourceUrl")).ok()
        .and_then(|url| public_hosts(source, &url)).and_then(|hosts| {
            (1..=3).contains(&mode).then(|| hosts[(mode - 1) as usize].host_str().unwrap_or_default().to_owned())
        });
    let Some(host) = host else { return builder; };
    builder.redirect(reqwest::redirect::Policy::custom(move |attempt| {
        if attempt.previous().len() >= 10 { return attempt.error("too many redirects"); }
        if attempt.previous().last().is_some_and(|url| url.scheme() == "https") && attempt.url().scheme() != "https" {
            return attempt.error(tr("固定模式不允许将 HTTPS 降级为 HTTP"));
        }
        if attempt.url().host_str() != Some(host.as_str()) { return attempt.error(tr("固定模式不允许跳转到其他站点")); }
        attempt.follow()
    }))
}
pub(super) fn fixed_url_allowed(source: &Value, url: &reqwest::Url) -> bool {
    let mode = super::script::source_route(source);
    if mode == 0 { return true; }
    let Ok(mut home) = reqwest::Url::parse(field(source, "bookSourceUrl")) else { return false; };
    home.set_path("/"); home.set_query(None); home.set_fragment(None);
    public_hosts(source, &home).is_some_and(|hosts| url.host_str() == hosts[(mode - 1) as usize].host_str() && url.port() == home.port())
}

fn chapter_key(raw: &str) -> String {
    let raw = page_address(raw);
    if let Ok(mut url) = reqwest::Url::parse(raw)
        && let Some(domain) = url
            .domain()
            .and_then(|h| h.strip_prefix("m.").or_else(|| h.strip_prefix("www.")))
        && domain.contains('.')
    {
        let host = domain.to_owned();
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
    (mobile.origin() == origin.origin() && desktop_hosts(&mobile)?.contains(url)).then_some(mobile)
}

#[derive(Default)]
struct RouteHistory {
    route: usize,
    successes: u8,
}
impl RouteHistory {
    fn order(&self) -> Vec<usize> {
        let mut routes = vec![0, 1, 2];
        if self.successes >= 2 && self.route < routes.len() {
            routes.remove(self.route);
            routes.insert(0, self.route);
        }
        routes
    }
    fn success(&mut self, route: usize) {
        self.successes = if self.route == route { self.successes.saturating_add(1) } else { 1 };
        self.route = route;
    }
}
type RouteCache = std::collections::HashMap<String, RouteHistory>;
static ROUTES: std::sync::LazyLock<std::sync::Mutex<RouteCache>> =
    std::sync::LazyLock::new(Default::default);

type PageData = (Vec<u8>, String, String, String);
// Only transport runs on these workers. Rule evaluation stays on its original
// thread, preserving book variables and the script cancellation context.
static PAGE_REQUESTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct RequestSlot;
impl Drop for RequestSlot {
    fn drop(&mut self) { PAGE_REQUESTS.fetch_sub(1, Ordering::Relaxed); }
}
fn fetch_page(
    client: &reqwest::blocking::Client,
    request: reqwest::blocking::Request,
    retry_timeout: bool,
    stop: Option<&AtomicBool>,
) -> Result<PageData, String> {
    let retry_timeout = retry_timeout && request.method() == reqwest::Method::GET && request.body().is_none();
    let tls_retry = request.url().scheme() == "https"
        && request.method() == reqwest::Method::GET && request.body().is_none();
    let backup = if tls_retry || retry_timeout { request.try_clone() } else { None };
    let response = client.execute(request).or_else(|error| {
        let Some(request) = backup else { return Err(error); };
        if stop.is_some_and(|s| s.load(Ordering::Relaxed)) { return Err(error); }
        if qimao_header_error(&error, &request) {
            return certificates::builder(&super::script::current_source())
                .map_err(|_| error)?
                .http1_ignore_invalid_headers_in_responses(true).build()?.execute(request);
        }
        if tls_retry && error.is_connect() && handshake_eof(&error) {
            return certificates::builder_for_tls(&super::script::current_source(), true)
                .map_err(|_| error)?.build()?.execute(request);
        }
        if retry_timeout && error.is_timeout() { return client.execute(request); }
        Err(error)
    }).map_err(request_error).and_then(checked_page)?;
    if stop.is_some_and(|s| s.load(Ordering::Relaxed)) { return Err(tr("任务已取消").into()); }
    response_data(response, 8 * 1024 * 1024)
}

struct PageRace {
    receiver: std::sync::mpsc::Receiver<(usize, Result<PageData, String>)>,
    stop: std::sync::Arc<AtomicBool>,
}
impl Drop for PageRace {
    fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); }
}
impl PageRace {
    fn new(client: reqwest::blocking::Client, requests: Vec<(usize, reqwest::blocking::Request)>, retry_timeout: bool) -> Self {
        Self::with_fetch(client, requests, move |client, request, stop| fetch_page(client, request, retry_timeout, Some(stop)))
    }
    fn with_fetch(client: reqwest::blocking::Client, requests: Vec<(usize, reqwest::blocking::Request)>, fetch: impl Fn(&reqwest::blocking::Client, reqwest::blocking::Request, &AtomicBool) -> Result<PageData, String> + Send + Sync + 'static) -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let fetch = std::sync::Arc::new(fetch);
        for (index, request) in requests {
            let sender = sender.clone();
            let stop = stop.clone();
            let client = client.clone();
            let restore_context = super::script::transport_context();
            let fetch = fetch.clone();
            std::thread::spawn(move || {
                restore_context();
                loop {
                    if stop.load(Ordering::Relaxed) { return; }
                    if PAGE_REQUESTS.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| (n < 12).then_some(n + 1)).is_ok() { break; }
                    std::thread::sleep(Duration::from_millis(10));
                }
                let _slot = RequestSlot;
                if stop.load(Ordering::Relaxed) { return; }
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fetch(&client, request, &stop)))
                    .unwrap_or_else(|_| Err(tr("网页请求线程异常退出，请重试").into()));
                let _ = sender.send((index, result));
            });
        }
        Self { receiver, stop }
    }
    fn next(&self, cancel: Option<&AtomicBool>) -> Result<Option<(usize, Result<PageData, String>)>, String> {
        loop {
            if cancel.is_some_and(|s| s.load(Ordering::Relaxed)) || super::script::is_cancelled() {
                return Err(tr("任务已取消").into());
            }
            match self.receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(result) => return Ok(Some(result)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {},
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return Ok(None),
            }
        }
    }
}

#[track_caller]
fn read_page<T>(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    mut parse: impl FnMut(String, String, bool) -> Result<T, String>,
) -> Result<T, String> {
    read_page_with_retry(
        source,
        spec,
        base,
        key,
        page,
        None,
        |text, base, desktop, _| parse(text, base, desktop),
    )
}
#[track_caller]
fn read_page_with_retry<T>(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    retry: Option<&AtomicBool>,
    parse: impl FnMut(String, String, bool, &str) -> Result<T, String>,
) -> Result<T, String> {
    read_page_with_prefetch(source, spec, base, key, page, retry, None, parse)
}
#[track_caller]
fn read_page_with_prefetch<T>(
    source: &Value,
    spec: &str,
    base: &str,
    key: &str,
    page: usize,
    retry: Option<&AtomicBool>,
    prefetched: Option<Result<PageData, String>>,
    mut parse: impl FnMut(String, String, bool, &str) -> Result<T, String>,
) -> Result<T, String> {
    const LIMIT: u64 = 8 * 1024 * 1024;
    let (client, request) = page_request(source, spec, base, key, page, LIMIT)?.build_split();
    let request = request.map_err(request_error)?;
    let base_url = request.url().to_string();
    let mut read = |data: Result<PageData, String>, candidate: &reqwest::Url, desktop: bool| {
        let (data, final_url, kind, _) = data?;
        // Preserve the original address for relative links and cache keys unless redirected.
        let url = if desktop && candidate.as_str() == final_url {
            base_url.clone()
        } else {
            final_url.clone()
        };
        let (text, url) = decoded_page(data, url, kind)?;
        parse(text, url, desktop, &final_url).map_err(|error| {
            if error.is_empty() {
                tr("网页已打开，但未匹配到书源规则所需的内容").to_owned()
            } else {
                error
            }
        })
    };
    // Imported m. sources also yield absolute desktop links. Keep their
    // original base for relative links and never forward private headers.
    let Some(hosts) = page_hosts(source, &request) else {
        if !fixed_url_allowed(source, request.url()) {
            return Err(tr("此请求无法安全切换固定站点，请使用自动模式").into());
        }
        let candidate = request.url().clone();
        let data = prefetched.unwrap_or_else(|| fetch_page(&client, request, retry.is_some(), retry));
        return read(data, &candidate, false)
            .map_err(|error| if public_pages::terminal(&error) || error == tr("任务已取消") { error }
                else { format!("{} · {error}\nURL: {candidate}", candidate.host_str().unwrap_or_default()) });
    };
    // Keep preferences separate for each source and parser entry (search, details,
    // catalog or body). A successful HTTP response alone never marks a route good.
    let route_key = format!("{}|{}|{}", source, hosts[0].origin().ascii_serialization(), std::panic::Location::caller());
    let order = route_indices(source, ROUTES.lock().ok().and_then(|cache| cache.get(&route_key).map(RouteHistory::order))
        .unwrap_or_else(|| vec![0, 1, 2]));
    let mut requests = Vec::new();
    for index in order {
        let Some(candidate) = route_request(&request, &hosts[index], index != 2) else { continue; };
        requests.push((index, candidate));
    }
    let race = PageRace::new(client, requests, retry.is_some());
    let mut errors = Vec::new();
    while let Some((index, data)) = race.next(retry)? {
        let label = hosts[index].host_str().unwrap_or_default();
        match read(data, &hosts[index], index != 2) {
            Ok(result) => {
                if let Ok(mut cache) = ROUTES.lock() {
                    if cache.len() >= 256 && !cache.contains_key(&route_key) { cache.clear(); }
                    cache.entry(route_key.clone()).or_default().success(index);
                }
                return Ok(result);
            }
            Err(error) => {
                #[cfg(test)]
                eprintln!("route_failed target={} error={error}", hosts[index]);
                if retry.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
                    return Err(tr("任务已取消").into());
                }
                if let Ok(mut cache) = ROUTES.lock() {
                    if cache.get(&route_key).is_some_and(|h| h.route == index) { cache.remove(&route_key); }
                }
                errors.push(format!("{label} · {error}"));
                super::script::request(source, base, key, page);
            }
        }
    }
    if retry.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(tr("任务已取消").into());
    }
    Err(errors.join("\n"))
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
                .and_then(|(s, n)| {
                    n.split(':').map(str::parse::<usize>).collect::<Result<Vec<_>, _>>()
                        .ok().map(|indices| (s, indices))
                })
                .unwrap_or((step, Vec::new()));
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
            let mut text_pattern = None;
            let raw_selector = if legacy_text.is_none()
                && needle.is_none()
                && let Some((prefix, pattern)) = raw_selector
                    .strip_suffix(')')
                    .and_then(|s| s.rsplit_once(":matches("))
            {
                if prefix.contains(',') || pattern.trim().is_empty() {
                    return Err(unsupported());
                }
                text_pattern = Some(
                    regex::RegexBuilder::new(pattern.trim())
                        .size_limit(1024 * 1024)
                        .build()
                        .map_err(|_| unsupported())?,
                );
                if prefix.is_empty() { "*" } else { prefix }
            } else {
                raw_selector
            };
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
                if let Some(re) = &text_pattern {
                    return re.is_match(plain(*e).trim());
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
                            .filter(|(i, _)| !excluded.contains(i))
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
    // Website navigation is independent of imported explore rules. Keep
    // dedicated API/builtin integrations, but discover ordinary websites first.
    if discovery::categories(source).is_empty()
        && let Ok(entries) = discovery::discover(source)
        && !entries.is_empty()
    {
        return Ok(with_homepage(source, entries));
    }
    let mut entries = configured_categories(source)?;
    entries.retain(|(_, url)| !url.trim().is_empty());
    if entries.is_empty() {
        entries = discovery::categories(source);
    }
    if entries.is_empty() {
        entries = discovery::discover(source)?;
    }
    Ok(with_homepage(source, entries))
}
fn with_homepage(source: &Value, mut entries: Vec<(String, String)>) -> Vec<(String, String)> {
    let Ok(mut home) = reqwest::Url::parse(field(source, "bookSourceUrl")) else { return entries; };
    if !matches!(home.scheme(), "http" | "https") || !home.username().is_empty() || home.password().is_some() {
        return entries;
    }
    entries.retain(|(_, spec)| {
        let raw = spec.strip_prefix("auto:").unwrap_or(spec);
        home.join(raw).map_or(true, |url| url != home)
    });
    entries.insert(0, (tr("主页").into(), format!("auto:{home}")));
    entries
}
pub(super) fn inferred(spec: &str) -> bool {
    spec.starts_with("builtin:") || spec.starts_with("auto:")
}
pub(super) fn category_listing(source: &Value, name: &str, spec: &str, page: usize) -> Result<Vec<Book>, String> {
    if spec.starts_with("auto:") || super::script::allows_expired_certificate(source) {
        return discovery::category_listing(source, name, spec, page);
    }
    listing(source, spec, false, "", page)
}
pub(super) fn discover_categories(source: &Value) -> Result<Vec<(String, String)>, String> {
    // No navigation means discovery failed; do not mask it with a home entry.
    discovery::discover(source).map(|entries| if entries.is_empty() { entries } else { with_homepage(source, entries) })
}
mod discovery;
mod auto_read;
mod catalog_prefetch;
#[cfg(windows)]
mod dynamic_catalog;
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
            if books.is_empty() && (desktop || !search) {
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
            fetched_url: String::new(),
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

// Desktop templates often publish the same fields as Open Graph metadata
// even when their layout differs from the mobile source's selectors.
fn fill_book_metadata(book: &mut Book, html: &str, base: &str) -> bool {
    let doc = Html::parse_document(html);
    let mut has_title = false;
    for el in doc.select(&Selector::parse("meta[content]").unwrap()) {
        let Some(key) = el.attr("property").or_else(|| el.attr("name")) else {
            continue;
        };
        let value = el.attr("content").unwrap_or_default().trim();
        if value.is_empty() {
            continue;
        }
        let dest = match key {
            "og:novel:book_name" | "og:title" => {
                has_title = true;
                &mut book.title
            }
            "og:novel:author" | "book:author" | "author" => &mut book.author,
            "og:novel:category" => &mut book.kind,
            "og:novel:latest_chapter_name" => &mut book.latest,
            "og:description" => &mut book.intro,
            "og:image" if book.cover.is_empty() => {
                book.cover = absolute(base, value).unwrap_or_default();
                continue;
            }
            _ => continue,
        };
        if dest.is_empty() {
            *dest = value.to_owned();
        }
    }
    has_title
}

fn rule_details(source: &Value, book: Book) -> Result<Book, String> {
    if source["autoDiscover"].as_bool() == Some(true) || source["ruleBookInfo"].is_null() {
        return auto_read::details(source, &book);
    }
    super::script::book(&book);
    let url = &book.url;
    read_page_with_retry(source, url, url, "", 1, None, |text, base, desktop, final_url| {
        let mut book = book.clone();
        book.fetched_url = final_url.to_owned();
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
        let mut has_title = !title.is_empty();
        if let Node::Html(html) = &node {
            let previous = book.title.clone();
            if !has_title { book.title.clear(); }
            has_title |= fill_book_metadata(&mut book, html, &base);
            if book.title.is_empty() {
                let doc = Html::parse_document(html);
                let headings = doc.select(&Selector::parse("h1").unwrap()).map(plain)
                    .filter(|s| !s.is_empty() && s.chars().count() <= 80).collect::<Vec<_>>();
                if headings.len() == 1 { book.title = headings[0].clone(); has_title = true; }
            }
            if book.title.is_empty() { book.title = previous; }
        }
        let toc_rule = field(rules, "tocUrl").trim();
        let mut raw_toc = if matches!(toc_rule, "baseUrl" | "{{baseUrl}}") {
            base.clone()
        } else {
            node.url(toc_rule)?
        };
        if raw_toc.trim().is_empty() && let Node::Html(html) = &node {
            raw_toc = auto_read::catalog_link(final_url, html).unwrap_or_default();
            if raw_toc.is_empty() && auto_read::has_catalog(final_url, html) {
                raw_toc = final_url.to_owned();
            }
        }
        let toc = page_address(&raw_toc);
        if desktop && toc.is_empty() && (!toc_rule.is_empty() || !has_title) {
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
    })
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
    toc_progress(source, book, cancel, |_| {}, &mut None)
}
pub(super) fn toc_progress(
    source: &Value,
    book: &Book,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
    preview_link: &mut Option<Chapter>,
) -> Result<(Vec<Chapter>, bool), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err(tr("任务已取消").into());
    }
    if public_pages::use_public(source, &book.url) {
        return public_pages::toc(book).map(|items| (items, false));
    }
    match rule_toc(source, book, cancel, progress, preview_link) {
        Err(_) if public_pages::fan_book(&book.url) && !cancel.load(Ordering::Relaxed) => {
            public_pages::toc(book).map(|items| (items, false))
        }
        Err(error) if error.contains(tr("未解析到章节目录"))
            && !field(&source["ruleToc"], "chapterList").is_empty()
            && !cancel.load(Ordering::Relaxed) => {
                auto_read::toc(source, book, cancel, preview_link)
        }
        other => other,
    }
}
pub(super) fn valid_cached_catalog(book: &Book, chapters: &[Chapter]) -> bool {
    chapters.iter().all(|chapter| auto_read::valid_catalog_entry(&book.url, &chapter.url))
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

// This desktop template puts repeated chapters in CSS-hidden list rows.
fn yanqing_catalog_link(base: &str, text: &str) -> Option<String> {
    let root = reqwest::Url::parse(base).ok()?;
    let directory = root.join(".").ok()?;
    if !directory.path().starts_with("/book/") {
        return None;
    }
    let doc = Html::parse_document(text);
    let a = doc.select(&Selector::parse("a.btn-mulu[href]").unwrap()).next()?;
    let target = root.join(a.value().attr("href")?).ok()?;
    (target == directory.join("list1.html").ok()?).then(|| target.into())
}

fn yanqing_content(base: &str, text: &str) -> Option<String> {
    use base64::Engine;
    let url = reqwest::Url::parse(base).ok()?;
    if !url.path().starts_with("/book/") || !url.path().ends_with(".html") {
        return None;
    }
    let doc = Html::parse_document(text);
    doc.select(&Selector::parse("h2.chapter-title").unwrap()).next()?;
    let buttons = Selector::parse("div.read_btn").unwrap();
    if doc.select(&buttons).count() != 2 {
        return None;
    }
    // Both identifiers are randomized between responses. Decode the literal
    // paragraph data; never execute or depend on the site's decoder name.
    let blocks = regex::Regex::new(r#"^document\.writeln\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.[A-Za-z_$][A-Za-z0-9_$]*\(\s*['"]([A-Za-z0-9+/=]+)['"]\s*\)\s*\)\s*;?$"#).ok()?;
    let mut content = String::new();
    let mut in_body = false;
    for el in doc.select(&Selector::parse("div.read_btn, script").unwrap()) {
        if el.value().name() == "div" {
            if in_body { break; }
            in_body = true;
            continue;
        }
        if !in_body { continue; }
        let script = el.text().collect::<String>();
        let Some(capture) = blocks.captures(script.trim()) else { continue; };
        let data = base64::engine::general_purpose::STANDARD.decode(&capture[1]).ok()?;
        let paragraph = String::from_utf8(data).ok()?;
        if !paragraph.starts_with("<p>") || !paragraph.ends_with("</p>") {
            return None;
        }
        content.push_str(&paragraph);
        if content.len() > 2 * 1024 * 1024 { return None; }
    }
    (!content.is_empty()).then_some(content)
}

fn yanqing_directory(base: &str, text: &str) -> Option<(Vec<Chapter>, String)> {
    let root = reqwest::Url::parse(base).ok()?;
    let directory = root.join(".").ok()?;
    if !directory.path().starts_with("/book/") {
        return None;
    }
    let doc = Html::parse_document(text);
    let list = doc.select(&Selector::parse("ul.yanqing_list.ycxsid").unwrap()).next()?;
    let styles = doc.select(&Selector::parse("style").unwrap())
        .map(|el| el.text().collect::<String>()).collect::<Vec<_>>().join("\n");
    let hidden = regex::Regex::new(r"ul\.yanqing_list\s*>\s*li:nth(-last)?-child\(\s*(\d+)\s*\)\s*\{\s*display\s*:\s*none\s*;?\s*\}").ok()?;
    let masks: Vec<_> = hidden.captures_iter(&styles).filter_map(|c| {
        Some((c.get(1).is_some(), c[2].parse::<usize>().ok()?))
    }).collect();
    let rows: Vec<_> = list.select(&Selector::parse("li").unwrap()).collect();
    let mut entries = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if masks.iter().any(|&(last, n)| n == if last { rows.len() - i } else { i + 1 }) {
            continue;
        }
        let a = row.select(&Selector::parse("a[href]").unwrap()).next()?;
        let url = root.join(a.value().attr("href")?).ok()?;
        let title = plain(a);
        if url.origin() != root.origin() || !url.path().starts_with(directory.path())
            || !url.path().ends_with(".html") || title.is_empty() {
            return None;
        }
        entries.push(Chapter { title, url: url.into(), ..Default::default() });
    }
    let next = doc.select(&Selector::parse(".page_num a[href]").unwrap())
        .find(|a| plain(*a) == "下一页")
        .and_then(|a| root.join(a.value().attr("href")?).ok())
        .filter(|u| u.origin() == root.origin() && u.path().starts_with(directory.path())
            && u.path().strip_prefix(directory.path())
                .and_then(|s| s.strip_prefix("list"))
                .and_then(|s| s.strip_suffix(".html"))
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())))
        .map(String::from).unwrap_or_default();
    (!entries.is_empty()).then_some((entries, next))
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
// A visible start-reading link is an entry to inspect, never a complete catalog.
fn start_reading(doc: &Html, base: &str) -> Option<Chapter> {
    let page = reqwest::Url::parse(base).ok()?;
    let domain = page.domain()?;
    let root = domain.strip_prefix("www.").unwrap_or(domain);
    let suffix = format!(".{root}");
    if !matches!(page.scheme(), "http" | "https") || !root.contains('.') {
        return None;
    }
    let anchors = Selector::parse("a[href]").unwrap();
    let mut links = doc.select(&anchors).filter_map(|el| {
        let label = plain(el).split_whitespace().collect::<String>();
        if !matches!(
            label.as_str(),
            "立即阅读" | "开始阅读" | "阅读第一章" | "立即閱讀" | "開始閱讀" | "閱讀第一章"
        ) {
            return None;
        }
        let url = page.join(el.attr("href")?).ok()?;
        let host = url.domain()?;
        if !(host == root || host.ends_with(&suffix))
            || url.scheme() != page.scheme()
            || url.port() != page.port()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url == page
            || url.as_str().contains(",{")
        {
            return None;
        }
        Some(url)
    });
    let first = links.next()?;
    if links.any(|url| url != first) {
        return None;
    }
    Some(Chapter {
        title: tr("第一章试读").into(),
        url: first.into(),
        ..Default::default()
    })
}

fn rule_toc(
    source: &Value,
    book: &Book,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
    preview_link: &mut Option<Chapter>,
) -> Result<(Vec<Chapter>, bool), String> {
    super::script::book(book);
    let rules = &source["ruleToc"];
    // This script loops through every page synchronously inside the JS time limit.
    let script = field(rules, "chapterList");
    if let Some(root) = reqwest::Url::parse(&book.url)
            .ok()
            .and_then(|u| bqg_book(&u))
    {
        let url = root.as_str();
        let public_source = serde_json::json!({"bookSourceUrl":field(source, "bookSourceUrl")});
        match read_page(&public_source, url, url, "", 1, |text, _, _| {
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
        return auto_read::toc(source, book, cancel, preview_link);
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
    let mut ordered = false;
    let reverse = list_rule.starts_with('-');
    let list_rule = list_rule.strip_prefix('-').unwrap_or(list_rule);
    let options = section_pages || field(rules, "nextTocUrl").trim() == "option@value";
    let mut numeric_archive = false;
    let next_rule = field(rules, "nextTocUrl");
    let scripted_index = next_rule.contains("baseUrl")
        && next_rule.contains("index_${")
        && next_rule.contains(".push(");
    let mut pending = None::<std::vec::IntoIter<String>>;
    let mut prefetch = None::<catalog_prefetch::CatalogBatch>;
    let page_limit = if options || scripted_index || next_rule.contains("下一页") || next_rule.contains("@js:") || next_rule.contains("<js>") {
        160
    } else {
        30
    };
    #[cfg(windows)]
    let mut rendered = HashSet::new();
    for page in 1..=page_limit {
        progress(page);
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("任务已取消").into());
        }
        visited.insert(toc_key(&url));
        if let Some(queue) = pending.as_ref()
            && prefetch.as_ref().is_none_or(|batch| !batch.contains(&url))
        {
            let urls = std::iter::once(url.clone()).chain(queue.as_slice().iter()
                .filter(|url| !visited.contains(&toc_key(url))).cloned()).take(3).collect::<Vec<_>>();
            prefetch = catalog_prefetch::CatalogBatch::new(source, &urls, page);
        }
        let cached = if let Some(batch) = prefetch.as_mut() { batch.take(&url, cancel)? } else { None };
        let (entries, next, base, enumerated) = read_page_with_prefetch(
            source,
            &url,
            &url,
            "",
            page,
            Some(cancel),
            cached,
            |text, base, desktop, _final_url| {
                let mut entries = Vec::new();
                if let Some(link) = auto_read::catalog_link(_final_url, &text)
                    && !visited.contains(&toc_key(&link))
                {
                    #[cfg(test)]
                    eprintln!("catalog_entry page={page} response={_final_url} target={link}");
                    return Ok((entries, link, _final_url.to_owned(), false));
                }
                if let Some((entries, next)) = yanqing_directory(_final_url, &text) {
                    ordered = true;
                    return Ok((entries, next, _final_url.to_owned(), false));
                }
                if let Some(next) = yanqing_catalog_link(_final_url, &text) {
                    return Ok((Vec::new(), next, _final_url.to_owned(), false));
                }
                if page == 1
                    && discovery::redirected_site(source, _final_url)
                    && text.contains("正文")
                    && let Ok(root) = reqwest::Url::parse(_final_url)
                    && root.path().ends_with('/')
                    && root.path() != "/"
                    && let Some(directory) = bqg_directory(&root, &text)
                {
                    ordered = true;
                    return Ok((directory, String::new(), base, false));
                }
                let locks = public_pages::qq_locks(&base, &text);
                let node = Node::page(text);
                let mut items = node
                    .list(list_rule)
                    .map_err(|e| format!("chapterList · {e}"))?;
                #[cfg(test)]
                eprintln!("catalog_rows page={page} response={_final_url} rule={list_rule} count={}", items.len());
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
                    if !auto_read::valid_catalog_entry(&book.url, &url) { continue; }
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
                            return Ok((entries, String::new(), base, false));
                        }
                        if page == 1 && preview_link.is_none() {
                            *preview_link = start_reading(&doc, _final_url);
                        }
                        #[cfg(windows)]
                        if page == 1
                            && dynamic_catalog::has_directory_tab(&doc)
                            && rendered.insert(_final_url.to_owned())
                        {
                            let chapters = dynamic_catalog::load(_final_url, cancel)?;
                            return Ok((chapters, String::new(), base, false));
                        }
                    }
                    return Err(tr("未解析到章节目录").into());
                }
                let (enumerated, next) = if pending.is_some() {
                    (false, String::new())
                } else if section_pages && page == 1 {
                    (false, book.toc_url.clone())
                } else {
                    page_links(&node, field(rules, "nextTocUrl"))
                        .map_err(|e| format!("nextTocUrl · {e}"))?
                };
                if entries.is_empty() && next.trim().is_empty() {
                    return Err(tr("未解析到章节目录").into());
                }
                Ok((entries, next, base, enumerated))
            },
        )?;
        if enumerated && pending.is_none() {
            let links = next.lines().map(str::trim).filter(|s| !s.is_empty())
                .map(|link| absolute(&base, link)).collect::<Result<Vec<_>, _>>()?;
            if links.len() >= page_limit { return Err(tr("目录分页超过本轮读取上限").into()); }
            pending = Some(links.into_iter());
        }
        for entry in entries {
            if seen.insert(chapter_key(&entry.url)) {
                chapters.push(entry);
            }
            if chapters.len() > 20000 {
                return Err(tr("章节目录过大").into());
            }
        }
        visited.insert(toc_key(&base));
        #[cfg(test)]
        eprintln!("catalog_advance page={page} base={base} next={next} visited={visited:?}");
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
                } else if reverse && !ordered {
                    chapters.reverse();
                }

                Ok((chapters, repeated && !exhausted_options))
            };
        };
        url = next;
    }
    Err(tr("目录分页超过本轮读取上限").into())
}
// An array enumerates the remaining catalog/body pages, even with one URL.
// Preserve that distinction instead of repeatedly evaluating it on subpages.
fn page_links(node: &Node, rule: &str) -> Result<(bool, String), String> {
    let (enumerated, links) = if let Some(value) = node.scripted(rule)? {
        let enumerated = value.is_array();
        if let Value::Array(values) = &value
            && values.iter().any(|value| !value.is_string()) {
            return Err("nextContentUrl array contains a non-string URL".into());
        }
        (enumerated, super::script::string(value))
    } else { (false, node.text(rule)?) };
    // Top and bottom navigation commonly repeat the same next-page link.
    // Repetition alone does not turn a single-step rule into a page array.
    let mut seen = HashSet::new();
    let links: Vec<_> = links.lines().map(str::trim).filter(|s| !s.is_empty())
        .filter(|link| seen.insert((*link).to_owned())).collect();
    Ok((enumerated || links.len() > 1, links.join("\n")))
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
        return auto_read::content(source, chapter, cancel);
    }
    let mut url = chapter.url.clone();
    if field(rules, "content").trim() == "$.chapter.htmlContent"
        && let Ok(mut parsed) = reqwest::Url::parse(&url)
        && parsed.scheme() == "https" && parsed.query().is_none() && parsed.fragment().is_none()
        && parsed.username().is_empty() && parsed.password().is_none()
        && matches!(parsed.domain(), Some("heiyan.com" | "www.heiyan.com" | "m.heiyan.com"))
        && let Some(path) = parsed.path().strip_prefix("/book/")
        && let Some((book_id, chapter_id)) = path.split_once('/')
        && !book_id.is_empty() && book_id.bytes().all(|b| b.is_ascii_digit())
        && !chapter_id.is_empty() && chapter_id.bytes().all(|b| b.is_ascii_digit())
    {
        let chapter_id = chapter_id.to_owned();
        parsed.set_host(Some("a.heiyan.com")).map_err(|e| e.to_string())?;
        parsed.set_path(&format!("/ajax/chapter/content/{chapter_id}"));
        url = parsed.into();
    }
    let mut visited = HashSet::new();
    let mut page_queue: Option<std::collections::VecDeque<String>> = None;
    let mut output = String::new();
    for page in 1..=20 {
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("任务已取消").into());
        }
        if !visited.insert(url.clone()) {
            return Err(tr("正文分页出现循环").into());
        }
        let (content, next, base, enumerated) =
            read_page_with_retry(source, &url, &url, "", page, Some(cancel), |text, base, _desktop, _| {
                if public_pages::purchase(&base, &text) {
                    return Err(tr(public_pages::LOCKED).into());
                }
                if let Some(content) = yanqing_content(&base, &text) {
                    // This template's navigation points to the next chapter, not a body page.
                    return Ok((content, String::new(), base, false));
                }
                let node = Node::page(text);
                if field(rules, "content").trim() == "$.chapter.htmlContent"
                    && reqwest::Url::parse(&base).is_ok_and(|url| url.domain() == Some("a.heiyan.com"))
                    && let Node::Json(value) = &node
                    && value["chapter"]["free"].as_bool() == Some(false)
                {
                    return Err(tr(public_pages::LOCKED).into());
                }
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
                let content = if content.is_empty() && let Node::Html(html) = &node {
                    auto_read::body_fragment(html).unwrap_or_default()
                } else {
                    content
                };
                if content.is_empty() {
                    return Err(tr("未解析到正文，可能需要登录或规则已失效").into());
                }
                let (enumerated, mut next) = if page_queue.is_some() {
                    (false, String::new())
                } else {
                    page_links(&node, field(rules, "nextContentUrl"))
                        .map_err(|e| format!("nextContentUrl · {e}"))?
                };
                if next.is_empty() && field(rules, "nextContentUrl").trim().is_empty()
                    && let Node::Html(html) = &node
                {
                    next = auto_read::content_next(&base, html).unwrap_or_default();
                }
                Ok((content, next, base, enumerated))
            })?;
        if enumerated && page_queue.is_none() {
            let links = next.lines().map(str::trim).filter(|s| !s.is_empty())
                .map(|link| absolute(&base, link)).collect::<Result<std::collections::VecDeque<_>, _>>()?;
            if links.len() > 19 { return Err(tr("正文分页超过本轮读取上限").into()); }
            page_queue = Some(links);
        }
        let next = if let Some(queue) = page_queue.as_mut() {
            queue.pop_front().unwrap_or_default()
        } else { next };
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
    #[test]
    fn independent_subsites_keep_their_configured_host_and_entry_path() {
        let raw = "https://jw.laikan.com/index";
        let source = serde_json::json!({"bookSourceUrl":raw});
        let url = reqwest::Url::parse(raw).unwrap();
        assert!(public_hosts(&source, &url).is_none());
        assert!(!supports_route_switch(raw));
        assert_eq!(site_homepage(raw, 0).as_deref(), Some(raw));
        assert!(site_homepage(raw, 1).is_none());
        assert!(desktop_host(reqwest::Url::parse("https://m.jw.laikan.com/index").unwrap()).is_none());
        assert!(supports_route_switch("https://m.example.co.uk/index"));
        assert!(!supports_route_switch("https://jw.example.co.uk/index"));
    }
    #[test]
    fn fixed_source_modes_select_exactly_one_candidate_and_default_to_auto() {
        let root = std::env::temp_dir().join(format!("reading-fixed-route-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let source = serde_json::json!({"bookSourceUrl":"https://m.fixed-route-test.example"});
        let key = field(&source, "bookSourceUrl").to_owned();
        for mode in [0, 1, 2, 3, 99] {
            let mut library = super::super::library::Library::default();
            library.settings.source_routes.insert(key.clone(), mode);
            super::super::library::save(&root, &library).unwrap();
            super::super::script::worker(root.clone(), std::sync::Arc::new(AtomicBool::new(false)));
            let expected = match mode { 1 => vec![0], 2 => vec![1], 3 => vec![2], _ => vec![2, 0, 1] };
            assert_eq!(route_indices(&source, vec![2, 0, 1]), expected);
            if (1..=3).contains(&mode) {
                let hosts = public_hosts(&source, &reqwest::Url::parse(&key).unwrap()).unwrap();
                for (index, host) in hosts.iter().enumerate() { assert_eq!(fixed_url_allowed(&source, host), index == (mode - 1) as usize); }
            }
        }
        super::super::script::worker(std::path::PathBuf::new(), std::sync::Arc::new(AtomicBool::new(false)));
        std::fs::remove_file(root.join("library.json")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn panicking_request_worker_returns_an_error_instead_of_disappearing() {
        let client = client().unwrap();
        let request = client.get("https://panic-test.example/").build().unwrap();
        let race = PageRace::with_fetch(client, vec![(0, request)], |_, _, _| -> Result<PageData, String> { panic!("simulated transport failure") });
        assert!(race.next(None).unwrap().unwrap().1.is_err());
    }
    #[test]
    fn racing_public_requests_returns_fast_route_before_slow_route_finishes() {
        use std::{io::{Read, Write}, net::TcpListener, sync::mpsc};
        let slow = TcpListener::bind("127.0.0.1:0").unwrap();
        let fast = TcpListener::bind("127.0.0.1:0").unwrap();
        let slow_url = format!("http://{}/", slow.local_addr().unwrap());
        let fast_url = format!("http://{}/", fast.local_addr().unwrap());
        let (release, wait) = mpsc::channel();
        let (started, active) = mpsc::channel();
        let slow_server = std::thread::spawn(move || {
            let (mut stream, _) = slow.accept().unwrap();
            let mut bytes = [0; 4096];
            let _ = stream.read(&mut bytes);
            started.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(5)).unwrap();
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nslow");
        });
        let fast_server = std::thread::spawn(move || {
            let (mut stream, _) = fast.accept().unwrap();
            let mut bytes = [0; 4096];
            let _ = stream.read(&mut bytes);
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfast").unwrap();
        });
        let client = client().unwrap();
        let race = PageRace::new(client.clone(), vec![(0, client.get(slow_url).build().unwrap()), (1, client.get(fast_url).build().unwrap())], false);
        active.recv_timeout(Duration::from_secs(3)).unwrap();
        let (index, data) = race.next(None).unwrap().unwrap();
        let stop = race.stop.clone();
        drop(race);
        release.send(()).unwrap();
        slow_server.join().unwrap();
        fast_server.join().unwrap();
        assert_eq!(index, 1);
        assert_eq!(data.unwrap().0, b"fast");
        assert!(stop.load(Ordering::Relaxed));
    }
    #[test]
    fn racing_results_keep_other_candidates_after_failure_and_honor_cancel() {
        let (sender, receiver) = std::sync::mpsc::channel();
        let race = PageRace { receiver, stop: std::sync::Arc::new(AtomicBool::new(false)) };
        sender.send((0, Err("HTTP 404".into()))).unwrap();
        sender.send((2, Ok((b"body".to_vec(), "https://m.example.org/".into(), "text/html".into(), String::new())))).unwrap();
        assert!(race.next(None).unwrap().unwrap().1.is_err());
        assert_eq!(race.next(None).unwrap().unwrap().0, 2);
        let cancel = AtomicBool::new(true);
        assert!(race.next(Some(&cancel)).is_err());
    }
    #[test]
    fn route_preference_requires_repeated_parser_success() {
        let mut history = RouteHistory::default();
        assert_eq!(history.order(), vec![0, 1, 2]);
        history.success(2);
        assert_eq!(history.order(), vec![0, 1, 2]);
        history.success(2);
        assert_eq!(history.order(), vec![2, 0, 1]);
        history.success(1);
        assert_eq!(history.order(), vec![0, 1, 2]);
        history.success(1);
        assert_eq!(history.order(), vec![1, 0, 2]);
    }
    #[test]
    fn desktop_sources_offer_all_three_public_routes() {
        let client = client().unwrap();
        for host in ["www.example.org", "example.org", "m.example.org"] {
            let source = serde_json::json!({"bookSourceUrl":format!("https://{host}")});
            let request = client.get(format!("https://{host}/book/a.html")).build().unwrap();
            let hosts = page_hosts(&source, &request).unwrap();
            assert_eq!(hosts.map(|u| u.host_str().unwrap().to_owned()), ["www.example.org", "example.org", "m.example.org"]);
            let other = client.get("https://other.org/book/a.html").build().unwrap();
            assert!(page_hosts(&source, &other).is_none());
            let private = client.get(request.url().clone()).header("Cookie", "private").build().unwrap();
            assert!(page_hosts(&source, &private).is_none());
        }
    }
    #[test]
    fn upgraded_chapter_protocol_keeps_three_routes_without_downgrading() {
        let source = serde_json::json!({"bookSourceUrl":"http://m.bqg6.xyz"});
        let client = client().unwrap();
        let request = client.get("https://www.bqg6.xyz/0_7/2046.html").build().unwrap();
        let hosts = page_hosts(&source, &request).unwrap();
        assert_eq!(hosts.clone().map(|u| u.host_str().unwrap().to_owned()), ["www.bqg6.xyz", "bqg6.xyz", "m.bqg6.xyz"]);
        assert!(hosts.iter().all(|u| u.scheme() == "https" && u.path() == "/0_7/2046.html"));
        let private = client.get(request.url().clone()).header("Authorization", "private").build().unwrap();
        assert!(page_hosts(&source, &private).is_none());
        let port = client.get("https://www.bqg6.xyz:8443/0_7/2046.html").build().unwrap();
        assert!(page_hosts(&source, &port).is_none());
    }
    #[test]
    fn yanqing_body_decodes_paragraphs_without_following_next_chapter() {
        let html = r#"<h2 class="chapter-title">第一章</h2><div class="read_btn"><a href="next.html">下一章</a></div><script>document.writeln(kxa.ya('PHA+aGVsbG88L3A+'));</script><div class="read_btn"></div><script>document.writeln(kxa.ya('PHA+YWR2ZXJ0PC9wPg=='));</script>"#;
        assert_eq!(yanqing_content("https://www.bbiquge.net/book/xjeee/first.html", html).as_deref(), Some("<p>hello</p>"));
        for decoder in ["tupuiiyv.kw", "_decoder.$decode", "abc.xyz"] {
            assert_eq!(yanqing_content("https://www.bbiquge.net/book/xjeee/first.html", &html.replace("kxa.ya", decoder)).as_deref(), Some("<p>hello</p>"));
        }
        assert!(yanqing_content("https://www.bbiquge.net/book/xjeee/first.html", &html.replace("PHA+aGVsbG88L3A+", "invalid")).is_none());
    }
    #[test]
    fn yanqing_catalog_filters_hidden_rows_and_keeps_page_order() {
        assert_eq!(yanqing_catalog_link("https://www.bbiquge.net/book/xjeee/", r#"<a class="btn-mulu" href="/book/xjeee/list1.html">查看更多章节...</a>"#).as_deref(), Some("https://www.bbiquge.net/book/xjeee/list1.html"));
        assert!(yanqing_catalog_link("https://www.bbiquge.net/book/xjeee/", r#"<a class="btn-mulu" href="/book/other/list1.html">查看更多章节...</a>"#).is_none());
        let html = r#"<style>ul.yanqing_list>li:nth-child(1){display:none}ul.yanqing_list>li:nth-last-child(1){display:none}</style>
        <ul class="yanqing_list ycxsid"><li><a href="last.html">最新章节</a></li><li><a href="first.html">第一章</a></li><li><a href="second.html">第二章</a></li><li><a href="ad.html">隐藏项</a></li></ul>
        <div class="page_num"><a href="list0.html">上一页</a><a href="list2.html">下一页</a></div>"#;
        let (entries, next) = yanqing_directory("https://www.bbiquge.net/book/xjeee/list1.html", html).unwrap();
        assert_eq!(entries.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), vec!["第一章", "第二章"]);
        assert_eq!(entries[0].url, "https://www.bbiquge.net/book/xjeee/first.html");
        assert_eq!(next, "https://www.bbiquge.net/book/xjeee/list2.html");
        assert!(yanqing_directory("https://www.bbiquge.net/book/xjeee/list1.html", &html.replace("first.html", "/book/other/first.html")).is_none());
    }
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
    fn legado_exclusion_accepts_multiple_indices_per_parent() {
        let rows = (0..12).map(|i| format!("<dd><a href='/{i}'>Row {i}</a></dd>")).collect::<String>();
        let node = Node::page(format!("<dl>{rows}</dl><dl>{rows}</dl>"));
        let items = node.list("tag.dl@tag.dd!0:1:2:3:4:5:6:7:8@tag.a").unwrap();
        assert_eq!(items.len(), 6);
        assert_eq!(items[0].url("href").unwrap(), "/9");
        assert_eq!(items[3].url("href").unwrap(), "/9");
        assert_eq!(node.list("tag.dl@tag.dd!0").unwrap().len(), 22);
        assert!(node.list("tag.dd!0:oops").is_err());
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
    fn heiyan_directory_rule_maps_actual_chapter_to_public_api() {
        let row = Node::page(r#"<a href="https://www.heiyan.com/book/139053/11230357">第一章</a>"#.into());
        assert_eq!(row.url(r#"a@href##\d+$##https://a.heiyan.com/ajax/chapter/content/$0##"#).unwrap(), "https://a.heiyan.com/ajax/chapter/content/11230357");
    }
    #[test]
    fn body_page_rule_preserves_array_semantics_for_one_or_many_pages() {
        if super::super::script::available().is_err() { return; }
        let node = Node::page("<p>body</p>".into());
        assert_eq!(page_links(&node, r#"<js>["28968186_2.html", "28968186_3.html"]</js>"#).unwrap(),
            (true, "28968186_2.html\n28968186_3.html".into()));
        assert_eq!(page_links(&node, r#"<js>["28968186_2.html"]</js>"#).unwrap(), (true, "28968186_2.html".into()));
        assert_eq!(page_links(&node, r#"<js>[]</js>"#).unwrap(), (true, String::new()));
        assert_eq!(page_links(&node, r#"<js>"28968186_2.html"</js>"#).unwrap(), (false, "28968186_2.html".into()));
    }
    #[test]
    fn repeated_navigation_links_remain_single_step_pagination() {
        let node = Node::page(r#"<a href="/chapter_2/">下一页</a><div>正文</div><a href="/chapter_2/">下一页</a>"#.into());
        assert_eq!(page_links(&node, "text.下一页@href").unwrap(), (false, "/chapter_2/".into()));
        let second = Node::page(r#"<a href="/chapter_3/">下一页</a><a href="/chapter_3/">下一页</a>"#.into());
        assert_eq!(page_links(&second, "text.下一页@href").unwrap(), (false, "/chapter_3/".into()));
    }
    #[test]
    fn body_pagination_reads_three_pages_with_duplicate_next_links() {
        use std::{io::{Read, Write}, net::TcpListener};
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(10);
            let mut paths = Vec::new();
            while paths.len() < 3 && std::time::Instant::now() < deadline {
                let Ok((mut socket, _)) = listener.accept() else { std::thread::sleep(Duration::from_millis(10)); continue; };
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut bytes = [0; 4096];
                let count = socket.read(&mut bytes).unwrap();
                let text = String::from_utf8_lossy(&bytes[..count]);
                paths.push(text.lines().next().unwrap().split_whitespace().nth(1).unwrap().to_owned());
                let page = paths.len();
                let nav = if page < 3 { format!("<a href='/book/123/456_{}.html'>下一页</a>", page + 1) }
                    else { "<a href='/book/123/457.html'>下一章</a>".into() };
                let body = format!("{nav}<div id='nr1'><p>page-{page}</p></div>{nav}");
                write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
            }
            paths
        });
        let source = serde_json::json!({"bookSourceUrl":origin,"ruleContent":{"content":"#missing@html","nextContentUrl":"text.下一页@href"}});
        let chapter = Chapter { title:"test".into(), url:format!("{origin}/book/123/456.html"), ..Default::default() };
        let result = content(&source, &chapter, None, &AtomicBool::new(false));
        let paths = server.join().unwrap();
        let text = result.unwrap();
        for page in 1..=3 { assert!(text.contains(&format!("page-{page}"))); }
        assert!(!text.contains("下一页") && !text.contains("下一章"));
        assert_eq!(paths, ["/book/123/456.html", "/book/123/456_2.html", "/book/123/456_3.html"]);
    }
    #[test]
    fn catalog_page_array_is_consumed_once_without_repeating_suffix() {
        use std::{io::{Read, Write}, net::TcpListener};
        if super::super::script::available().is_err() { return; }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let base = format!("http://{}/wapbook-220807/", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(10);
            let mut paths = Vec::new();
            while paths.len() < 2 && std::time::Instant::now() < deadline {
                let Ok((mut socket, _)) = listener.accept() else { std::thread::sleep(Duration::from_millis(10)); continue; };
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut bytes = [0; 4096];
                let count = socket.read(&mut bytes).unwrap();
                let text = String::from_utf8_lossy(&bytes[..count]);
                paths.push(text.lines().next().unwrap().split_whitespace().nth(1).unwrap().to_owned());
                let body = format!("<ul class='chapter'><li><a href='/book/220807/{}.html'>章{}</a></li></ul>", paths.len(), paths.len());
                write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
            }
            paths
        });
        let source = serde_json::json!({"bookSourceUrl":base,"ruleToc":{"chapterList":".chapter a","chapterName":"text","chapterUrl":"href","nextTocUrl":"@js:[baseUrl.replace(/\\/$/, '') + '_2/']"}});
        let book = Book { title:"test".into(), url:base.clone(), source:base, ..Default::default() };
        let result = toc(&source, &book, &AtomicBool::new(false));
        let paths = server.join().unwrap();
        assert_eq!(result.unwrap().0.len(), 2);
        assert_eq!(paths, ["/wapbook-220807/", "/wapbook-220807_2/"]);
    }
    #[test]
    fn enumerated_catalog_prefetch_preserves_all_page_order() {
        use std::{io::{Read, Write}, net::TcpListener};
        if super::super::script::available().is_err() { return; }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let base = format!("http://{}/series/", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let mut received = Vec::new();
            for size in [1, 3, 1] {
                let end = std::time::Instant::now() + Duration::from_secs(8);
                let mut group = Vec::new();
                while group.len() < size && std::time::Instant::now() < end {
                    let Ok((mut socket, _)) = listener.accept() else { std::thread::sleep(Duration::from_millis(5)); continue; };
                    socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                    let mut bytes = [0; 4096];
                    let n = socket.read(&mut bytes).unwrap();
                    let path = String::from_utf8_lossy(&bytes[..n]).lines().next().unwrap().split_whitespace().nth(1).unwrap().to_owned();
                    let page = path.trim_end_matches('/').rsplit_once('_').map(|(_, n)| n.parse::<usize>().unwrap()).unwrap_or(1);
                    received.push(page); group.push((page, socket));
                }
                assert_eq!(group.len(), size);
                group.sort_by_key(|(page, _)| std::cmp::Reverse(*page));
                for (page, mut socket) in group {
                    let body = format!("<ul class='chapter'><a href='/{page}.html'>chapter-{page}</a></ul>");
                    write!(socket, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                }
            }
            received.sort(); received
        });
        let source = serde_json::json!({"bookSourceUrl":base,"ruleToc":{"chapterList":".chapter a","chapterName":"text","chapterUrl":"href","nextTocUrl":"@js:[2,3,4,5].map(n=>baseUrl.replace(/\\/$/,'')+'_'+n+'/')"}});
        let book = Book { title:"test".into(), url:base.clone(), source:base, ..Default::default() };
        let result = toc(&source, &book, &AtomicBool::new(false));
        let received = server.join().unwrap();
        assert_eq!(received, [1,2,3,4,5]);
        let (chapters, _) = result.unwrap();
        assert_eq!(chapters.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["chapter-1","chapter-2","chapter-3","chapter-4","chapter-5"]);
    }
    #[test]
    fn narrow_body_container_wins_over_navigation_wrapper() {
        let node = Node::page(r#"<div id="content"><nav>导航 上一章 下一章</nav><div id="htmlContent"><p>正文段落</p></div></div>"#.into());
        assert_eq!(node.text("#htmlContent@html||div#content@html").unwrap(), "正文段落");
        let mut book = Book::default();
        assert!(!fill_book_metadata(&mut book, r#"<meta name="author" content="示例作者">"#, "https://example.org/book/1"));
        assert_eq!(book.author, "示例作者");
    }
    #[test]
    #[ignore = "explicit live Heiyan diagnostic; requires network and executable build permission"]
    fn live_heiyan_directory_flow() {
        let fixture = std::fs::read_to_string("target/heiyan-catalog-recheck.html").unwrap();
        let rows = Node::page(fixture.clone()).list("li[id^=chapter]").unwrap();
        eprintln!("fixture_rows={} discovered_entry={:?}", rows.len(), auto_read::catalog_link("https://www.heiyan.com/chapter/139053", &fixture));
        for accept in [None, Some("*/*")] {
            let client = client().unwrap();
            let mut request = client.get("https://www.heiyan.com/chapter/139053").header("User-Agent", DESKTOP_AGENT);
            if let Some(value) = accept { request = request.header("Accept", value); }
            let response = request.send().unwrap();
            let final_url = response.url().to_string();
            let text = response.text().unwrap();
            eprintln!("direct accept={accept:?} url={final_url} rows={}", Node::page(text).list("li[id^=chapter]").unwrap().len());
        }
        let source = serde_json::json!({"bookSourceUrl":"https://www.heiyan.com", "ruleBookInfo":{"intro":"pre.note@text"},
            "ruleToc":{"chapterList":"li[id^=chapter]","chapterName":"a@text","chapterUrl":r"a@href##\d+$##https://a.heiyan.com/ajax/chapter/content/$0##","isVip":".isvip@text"},
            "ruleContent":{"content":"$.chapter.htmlContent"}});
        let book = Book { title:"Diagnostic".into(), url:"https://www.heiyan.com/book/139053".into(), source:"https://www.heiyan.com".into(), ..Default::default() };
        let cancel = AtomicBool::new(false);
        let book = details(&source, book).unwrap();
        eprintln!("detail={} fetched={} toc={}", book.url, book.fetched_url, book.toc_url);
        let (chapters, _) = toc_progress(&source, &book, &cancel, |_| {}, &mut None).unwrap();
        eprintln!("chapters={} first={}", chapters.len(), chapters[0].url);
        assert!(!chapters.is_empty());
        let body = content(&source, &chapters[0], chapters.get(1).map(|c| c.url.as_str()), &cancel).unwrap();
        eprintln!("body_chars={}", body.chars().count());
        assert!(!body.trim().is_empty());
    }
    #[test]
    #[ignore = "explicit live public-page diagnostic; needs network permission"]
    fn live_public_duplicate_navigation_and_body() {
        let source = serde_json::json!({"bookSourceUrl":"http://wap.xuanyge.info", "ruleContent":{"content":"#missing@textNodes","nextContentUrl":"text.下 页@href||text.下一页@href"}});
        let chapter = Chapter { title:"test".into(), url:"http://wap.xuanhuange.info/wapbook-203400-67563532/".into(), ..Default::default() };
        let next = "http://wap.xuanhuange.info/wapbook-203400-67563533/";
        let text = content(&source, &chapter, Some(next), &AtomicBool::new(false)).unwrap();
        eprintln!("public_body_characters={}", text.chars().count());
        assert!(text.chars().count() > 200);
    }
    #[test]
    #[ignore = "explicit live 23-page performance comparison; requires executable and network permission"]
    fn live_catalog_prefetch_comparison() {
        let source = serde_json::json!({"bookSourceUrl":"http://wap.xuanyge.info", "ruleToc":{"chapterList":".chapter li a","chapterName":"text","chapterUrl":"href","nextTocUrl":r#"@js:if(result.match(/\/(\d+)页/)){var n=result.match(/\/(\d+)页/)[1];baseUrl=baseUrl.replace(/(.+)\//,'$1');var list=[];for(var i=2;i<=n;i++){list.push(baseUrl+"_"+i+"/");}list}"#}});
        let book = Book { title:"Diagnostic".into(), url:"http://wap.xuanhuange.info/info-192737/".into(), toc_url:"http://wap.xuanhuange.info/wapbook-192737/".into(), source:"http://wap.xuanyge.info".into(), ..Default::default() };
        let mut baseline = None;
        for disabled in [true, false] {
            catalog_prefetch::DISABLED.with(|value| value.set(disabled));
            let timer = std::time::Instant::now();
            let result = toc(&source, &book, &AtomicBool::new(false));
            catalog_prefetch::DISABLED.with(|value| value.set(false));
            let (chapters, _) = result.unwrap();
            eprintln!("prefetch={} seconds={:.3} chapters={}", !disabled, timer.elapsed().as_secs_f64(), chapters.len());
            let urls = chapters.iter().map(|chapter| chapter.url.clone()).collect::<Vec<_>>();
            if let Some(expected) = &baseline { assert_eq!(expected, &urls); }
            else { assert!(!urls.is_empty()); baseline = Some(urls); }
        }
    }
    #[test]
    fn preview_link_uses_explicit_start_not_latest_or_another_site() {
        let base = "https://www.example.org/detail/7";
        let doc = Html::parse_document(
            r#"<a href="/last">最新章节</a><a href="//read.example.org/7/1"> 立即阅读 </a>"#,
        );
        assert_eq!(
            start_reading(&doc, base).unwrap().url,
            "https://read.example.org/7/1"
        );
        for html in [
            r#"<a href="https://badexample.org/7">立即阅读</a>"#,
            r#"<a href="/1">开始阅读</a><a href="/2">立即阅读</a>"#,
        ] {
            assert!(start_reading(&Html::parse_document(html), base).is_none());
        }
    }
    #[test]
    fn desktop_metadata_preserves_source_fields() {
        let mut book = Book {
            title: "原书名".into(),
            ..Default::default()
        };
        let html = r#"<meta property="og:title" content="书名 - 站名"><meta name="og:novel:author" content="作者"><meta property="og:image" content="/cover.jpg">"#;
        assert!(fill_book_metadata(
            &mut book,
            html,
            "https://example.org/books/1"
        ));
        assert_eq!(book.title, "原书名");
        assert_eq!(book.author, "作者");
        assert_eq!(book.cover, "https://example.org/cover.jpg");
    }
    #[test]
    fn desktop_request_only_changes_public_mobile_host() {
        let client = client().unwrap();
        let raw = "https://m.example.org/book/123.html?q=m.site";
        let target = "https://www.example.org/book/123.html?q=m.site";
        let get = client.get(raw).build().unwrap();
        let [www, bare, mobile] = page_hosts(&Value::Null, &get).unwrap();
        assert_eq!(www.as_str(), target);
        assert_eq!(bare.as_str(), "https://example.org/book/123.html?q=m.site");
        assert_eq!(mobile.as_str(), raw);
        assert_eq!(chapter_key(raw), chapter_key(bare.as_str()));
        let source = serde_json::json!({"bookSourceUrl":"https://m.example.org"});
        for url in [&www, &bare, &mobile] {
            let request = client.get(url.clone()).build().unwrap();
            assert_eq!(page_hosts(&source, &request), page_hosts(&source, &get));
        }
        assert_eq!(get.url().as_str(), raw);
        assert_eq!(chapter_key(raw), chapter_key(target));
        assert_ne!(
            chapter_key(raw),
            chapter_key("https://www.example.org/book/124.html")
        );
        for request in [
            client.post(raw),
            client.get(raw).body("private"),
            client.get(target),
            client.get("https://am.example.org/"),
            client.get(raw).header("Cookie", "a=b"),
            client.get("https://m.example.org/?token=abc"),
        ] {
            assert!(page_hosts(&Value::Null, &request.build().unwrap()).is_none());
        }
    }
    #[test]
    fn mobile_context_headers_allow_public_routes_but_do_not_leak_to_desktop() {
        let client = client().unwrap();
        let source = serde_json::json!({"bookSourceUrl":"http://m.example.org/"});
        let raw = "http://m.example.org/144/144344/";
        let request = client.get(raw).header("User-Agent", "mobile-custom")
            .header("origin", "http://m.example.org/").header("referer", raw)
            .header("sec-ch-ua-platform", "Android").header("x-requested-with", "cn.mujiankeji.mbrowser")
            .build().unwrap();
        let hosts = page_hosts(&source, &request).unwrap();
        for target in &hosts[..2] {
            let desktop = route_request(&request, target, true).unwrap();
            assert!(desktop.headers().keys().all(|key| !route_context_header(key.as_str())));
            assert_eq!(desktop.headers()["user-agent"], DESKTOP_AGENT);
        }
        let mobile = route_request(&request, &hosts[2], false).unwrap();
        assert_eq!(mobile.headers()["user-agent"], "mobile-custom");
        assert!(mobile.headers().contains_key("origin"));
        for key in ["cookie", "authorization", "x-api-key", "x-signature"] {
            let private = client.get(raw).header(key, "private").build().unwrap();
            assert!(page_hosts(&source, &private).is_none());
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
    fn matches_filters_page_links_before_indexing() {
        let node = Node::page(r#"<a class="c_next" href="/chapter">下一章</a><a class="c_next" href="/page">下一<b>页</b></a>"#.into());
        assert_eq!(node.url("a.c_next:matches(下一页)@href").unwrap(), "/page");
        assert_eq!(
            node.url("a.c_next:matches(^下一[页頁]$).0@href").unwrap(),
            "/page"
        );
        let last = Node::page(r#"<a class="c_next" href="/chapter">下一章</a>"#.into());
        assert!(
            last.url("a.c_next:matches(下一页)@href")
                .unwrap()
                .is_empty()
        );
        assert!(node.url("a:matches([)@href").is_err());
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
    #[test]
    fn homepage_is_first_without_duplicate_root_links() {
        let source = serde_json::json!({"bookSourceUrl":"https://www.example.org/path?q=x"});
        let entries = with_homepage(&source, vec![("Old home".into(), "/".into()), ("Rank".into(), "/rank".into())]);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].1, "auto:https://www.example.org/path?q=x");
        assert_eq!(entries[1].0, "Old home");
        assert_eq!(entries[2].0, "Rank");
        let entries = with_homepage(&source, entries);
        assert_eq!(entries.len(), 3, "configured homepage must not be duplicated");
    }
}
