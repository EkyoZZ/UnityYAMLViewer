//! JSON CMS collection APIs and compatible entries in a sites JSON document.
use super::*;
use std::{io::Read, time::Duration};
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn url<K: AsRef<str>>(api: &str, params: &[(K, String)]) -> Result<reqwest::Url, String> {
    let mut text = api.to_owned();
    let template = params
        .iter()
        .any(|(key, _)| text.contains(&format!("{{{}}}", key.as_ref())));
    if template {
        for (key, value) in params {
            text = text.replace(&format!("{{{}}}", key.as_ref()), &encode(value));
        }
    }
    let mut url = reqwest::Url::parse(&text).map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(tr("仅支持 HTTP/HTTPS CMS 接口").into());
    }
    if !template {
        let kept: Vec<_> = url
            .query_pairs()
            .filter(|(key, _)| !params.iter().any(|(name, _)| key == name.as_ref()))
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        url.set_query(None);
        let mut query = url.query_pairs_mut();
        for (key, value) in kept {
            query.append_pair(&key, &value);
        }
        for (key, value) in params {
            if !value.is_empty() {
                query.append_pair(key.as_ref(), value);
            }
        }
    }
    Ok(url)
}
fn parse(bytes: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| tr("CMS 接口必须返回 JSON").to_owned())?
        .trim_start_matches('\u{feff}');
    let mut value: Value =
        serde_json::from_str(text).map_err(|_| tr("CMS 接口必须返回 JSON").to_owned())?;
    if value.get("list").is_none()
        && value.get("sites").is_none()
        && value.get("data").is_some_and(Value::is_object)
    {
        value = value["data"].take();
    }
    if value.get("list").is_none() && value.get("sites").is_none() && value.get("class").is_none() {
        return Err(tr("CMS 接口未返回影片或分类列表").into());
    }
    Ok(value)
}
fn get<K: AsRef<str>>(
    api: &str,
    route: &str,
    params: &[(K, String)],
    headers: &Value,
    seconds: u64,
) -> Result<Value, String> {
    use super::runtime::diagnostics::{Trace, cause, diagnostic};
    let trace = Trace::new("cms", route, api, seconds);
    let target = url(api, params).inspect_err(|_| diagnostic(format!("{trace} stage=invalid_url")))?;
    let response = super::runtime::http_pool::CMS
        .send(|client| {
            let mut request = client
                .get(target)
                .timeout(Duration::from_secs(seconds.max(1)));
            if let Some(headers) = headers.as_object() {
                for (name, value) in headers {
                    if let Some(value) = value.as_str() {
                        request = request.header(name, value);
                    }
                }
            }
            request
        })
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| {
            diagnostic(format!("{trace} stage=send{}", cause(&error)));
            error.without_url().to_string()
        })?;
    let status = response.status().as_u16();
    let mut bytes = Vec::new();
    response
        .take(8 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .inspect_err(|e| diagnostic(format!("{trace} stage=read http={status} bytes={}{}",bytes.len(),cause(e))))
        .map_err(|e| e.to_string())?;
    if bytes.len() > 8 * 1024 * 1024 {
        diagnostic(format!("{trace} stage=body_too_large http={status}"));
        return Err(tr("响应文件过大").into());
    }
    parse(&bytes).inspect_err(|_| diagnostic(format!("{trace} stage=decode http={status} bytes={}",bytes.len())))
}
pub(super) fn request(
    site: &Site,
    route: &str,
    body: &Value,
    seconds: u64,
) -> Result<Value, String> {
    if route == "play" {
        let id = body["id"].as_str().unwrap_or_default();
        let flag = body["flag"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let direct = reqwest::Url::parse(id).ok().is_some_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && (Path::new(url.path())
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("m3u8"))
                    || crate::media_preview::is_media(Path::new(url.path())))
        }) || ["m3u8", "mp4", "hls", "direct", "直链"]
            .iter()
            .any(|name| flag.contains(name));
        return Ok(json!({"url":id,"parse":if direct{0}else{1},"header":site.ext["headers"]}));
    }
    let field = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| body.get(*key))
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| v.to_string())
            })
            .unwrap_or_default()
    };
    let ac = if route == "home" { "list" } else { "detail" };
    let ids = body["ids"]
        .as_array()
        .map(|ids| {
            ids.iter()
                .map(|id| {
                    id.as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| id.to_string())
                })
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_else(|| field(&["id"]));
    let mut params = vec![
        ("ac", ac.to_owned()),
        (
            "wd",
            if route == "search" {
                field(&["wd", "key"])
            } else {
                String::new()
            },
        ),
        ("pg", {
            let page = field(&["pg", "page"]);
            if page.is_empty() { "1".into() } else { page }
        }),
        (
            "t",
            if route == "category" {
                field(&["tid", "id"])
            } else {
                String::new()
            },
        ),
        (
            "ids",
            if route == "detail" {
                ids
            } else {
                String::new()
            },
        ),
    ];
    if route == "category" {
        if let Some(extend) = body["extend"].as_object() {
            for (key, value) in extend {
                if key.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                    && !["ac", "wd", "pg", "t", "ids"].contains(&key.as_str())
                {
                    params.push((key.as_str(), value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string())));
                }
            }
        }
    }
    let started = std::time::Instant::now();
    let mut value = get(&site.api, route, &params, &site.ext["headers"], seconds)?;
    if route == "home" {
        // ac=list often omits posters and episode URLs. Keep its classes but
        // fetch the detailed first page for actual cards and multi-line playback.
        let remaining = (seconds as f64 - started.elapsed().as_secs_f64())
            .ceil()
            .max(1.0) as u64;
        let mut detail = request(site, "homeVideo", body, remaining)?;
        detail["class"] = value["class"].take();
        if value.get("filters").is_some() {
            detail["filters"] = value["filters"].take();
        } else if value.get("filter").is_some() {
            detail["filters"] = value["filter"].take();
        }
        value = detail;
    }
    Ok(value)
}
pub(super) fn from_config(
    source: &subscriptions::Subscription,
    value: &Value,
) -> Result<(Vec<Site>, usize), String> {
    if let Some(entries) = value["sites"].as_array() {
        let mut sites = Vec::new();
        let mut seen = HashSet::new();
        let mut skipped = 0;
        for (index, entry) in entries.iter().take(2000).enumerate() {
            let raw_api = entry["api"]
                .as_str()
                .or_else(|| entry["url"].as_str())
                .unwrap_or("");
            let api = raw_api;
            let cms_type = entry["type"]
                .as_str()
                .is_some_and(|v| matches!(v, "cms" | "api"))
                || entry["type"] == 3
                || entry["type"] == 4
                || api.contains("/provide/vod");
            let parsed = reqwest::Url::parse(api).ok().or_else(|| {
                if api.starts_with('/') {
                    reqwest::Url::parse(&source.source).ok()?.join(api).ok()
                } else {
                    None
                }
            });
            let Some(api) = parsed.filter(|url| {
                matches!(url.scheme(), "http" | "https")
                    && !url.path().ends_with(".js")
                    && !url.path().ends_with(".jar")
            }) else {
                skipped += 1;
                continue;
            };
            if !cms_type {
                skipped += 1;
                continue;
            }
            let raw_key = entry["key"]
                .as_str()
                .or_else(|| entry["id"].as_str())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("cms-{index}"));
            let key = source.key(&raw_key);
            if !seen.insert(key.clone()) {
                continue;
            }
            let headers = entry
                .get("header")
                .or_else(|| entry.get("headers"))
                .or_else(|| value.get("header"))
                .cloned()
                .unwrap_or(Value::Null);
            sites.push(Site {
                key,
                name: entry["name"].as_str().unwrap_or(&raw_key).into(),
                api: if raw_api.starts_with("http://") || raw_api.starts_with("https://") {
                    raw_api.to_owned()
                } else {
                    api.to_string()
                },
                kind: SiteKind::Cms,
                parsing: super::parser::configuration(value,entry),
                enabled: entry["enabled"] != false
                    && entry["enable"] != false
                    && entry["enable"] != 0,
                searchable: entry["searchable"] != false && entry["searchable"] != 0,
                ext: json!({"headers":headers}),
                ..Default::default()
            });
        }
        if sites.is_empty() {
            return Err(tr("JSON 中没有兼容的 CMS 站点").into());
        }
        Ok((sites, skipped))
    } else {
        Ok((
            vec![Site {
                key: source.key("cms"),
                name: if source.name.trim().is_empty() {
                    "CMS".into()
                } else {
                    source.name.clone()
                },
                api: source.source.clone(),
                searchable: true,
                enabled: true,
                kind: SiteKind::Cms,
                ..Default::default()
            }],
            0,
        ))
    }
}
pub(super) fn load(
    source: &subscriptions::Subscription,
) -> Result<(Vec<Site>, Option<String>), String> {
    let value = if Path::new(&source.source).is_file() {
        let meta = std::fs::metadata(&source.source).map_err(|e| e.to_string())?;
        if meta.len() > 8 * 1024 * 1024 {
            return Err(tr("响应文件过大").into());
        }
        parse(&std::fs::read(&source.source).map_err(|e| e.to_string())?)?
    } else {
        let template = ["ac", "wd", "pg", "t", "ids"]
            .iter()
            .any(|key| source.source.contains(&format!("{{{key}}}")));
        let params = if template {
            vec![
                ("ac", "list".into()),
                ("wd", String::new()),
                ("pg", "1".into()),
                ("t", String::new()),
                ("ids", String::new()),
            ]
        } else {
            Vec::new()
        };
        get(&source.source, "subscription", &params, &Value::Null, 12)?
    };
    let (sites, skipped) = from_config(source, &value)?;
    Ok((
        sites,
        (skipped > 0).then(|| tr("已略过 {0} 个非 CMS 站点").replace("{0}", &skipped.to_string())),
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cms_http_contract_covers_home_search_category_detail_and_multiple_lines() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            for _ in 0..6 {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut request = Vec::new();
                let mut byte = [0];
                while !request.ends_with(b"\r\n\r\n") {
                    socket.read_exact(&mut byte).unwrap();
                    request.push(byte[0]);
                }
                let request = String::from_utf8(request).unwrap();
                let target = request
                    .lines()
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .nth(1)
                    .unwrap();
                let url = reqwest::Url::parse(&format!("http://{address}{target}")).unwrap();
                let query: HashMap<_, _> = url
                    .query_pairs()
                    .map(|(k, v)| (k.into_owned(), v.into_owned()))
                    .collect();
                tx.send(query.clone()).unwrap();
                let value = if query.get("ac").is_none_or(|ac| ac == "list") {
                    json!({"code":1,"class":[{"type_id":1,"type_name":"Movies"}],"list":[{"vod_id":42,"vod_name":"Fixture"}]})
                } else {
                    json!({"code":1,"pagecount":2,"list":[{"vod_id":42,"vod_name":"Fixture","vod_pic":"https://example.invalid/poster.png","vod_play_from":"lineA$$$lineB","vod_play_url":"Ep 1$https://example.invalid/a.m3u8$$$Ep 1$https://example.invalid/b.mp4"}]})
                };
                let body = serde_json::to_vec(&value).unwrap();
                write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).unwrap();
                socket.write_all(&body).unwrap();
            }
        });
        let mut source = subscriptions::Subscription::blank();
        source.kind = "cms".into();
        source.source = format!("http://{address}/api.php/provide/vod/");
        let (sites, warning) = load(&source).unwrap();
        assert!(warning.is_none());
        let site = &sites[0];
        site.initialize(5).unwrap();
        let home = site.request("home", &json!({}), 5).unwrap();
        assert_eq!(home["class"][0]["type_id"], 1);
        assert!(
            home["list"][0]["vod_pic"]
                .as_str()
                .unwrap()
                .ends_with("png")
        );
        let _ = site
            .request("search", &json!({"wd":"a & 中","pg":2}), 5)
            .unwrap();
        let _ = site
            .request("category", &json!({"tid":"1","page":"2"}), 5)
            .unwrap();
        let detail = site.request("detail", &json!({"ids":[42]}), 5).unwrap();
        let movie = movies(&detail).unwrap().remove(0);
        assert_eq!(episodes::lines(&movie).len(), 2);
        worker.join().unwrap();
        let queries: Vec<_> = rx.try_iter().collect();
        assert_eq!(queries.len(), 6);
        assert!(
            queries
                .iter()
                .any(|q| q.get("wd").is_some_and(|wd| wd == "a & 中"))
        );
        assert!(
            queries
                .iter()
                .any(|q| q.get("ids").is_some_and(|ids| ids == "42"))
        );
    }
    #[test]
    fn cms_query_preserves_tokens_and_encodes_search_and_category() {
        let value = url(
            "https://example.invalid/api.php/provide/vod?token=abc&ac=old",
            &[
                ("ac", "detail".into()),
                ("wd", "a & 中".into()),
                ("pg", "2".into()),
            ],
        )
        .unwrap();
        let query: HashMap<_, _> = value
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        assert_eq!(query["token"], "abc");
        assert_eq!(query["ac"], "detail");
        assert_eq!(query["wd"], "a & 中");
        let templated = url(
            "https://example.invalid/?ac={ac}&wd={wd}&pg={pg}",
            &[
                ("ac", "detail".into()),
                ("wd", "a&b".into()),
                ("pg", "1".into()),
            ],
        )
        .unwrap();
        assert!(
            templated
                .query_pairs()
                .any(|(k, v)| k == "wd" && v == "a&b")
        );
    }
    #[test]
    fn multisite_json_omits_spiders_and_keeps_names_and_headers() {
        let source = subscriptions::Subscription::blank();
        let value = json!({"sites":[{"key":"cms","name":"CMS A","type":"cms","api":"https://example.invalid/api.php/provide/vod/","header":{"Referer":"https://example.invalid/"}},{"key":"jar","type":3,"api":"csp_Demo"}]});
        let (sites, skipped) = from_config(&source, &value).unwrap();
        assert_eq!(sites.len(), 1);
        assert_eq!(skipped, 1);
        assert_eq!(sites[0].name, "CMS A");
        assert_eq!(
            sites[0].ext["headers"]["Referer"],
            "https://example.invalid/"
        );
    }
    #[test]
    fn cms_playback_rejects_web_parser_lines_and_accepts_direct_media() {
        let site = Site {
            kind: SiteKind::Cms,
            ..Default::default()
        };
        assert_eq!(
            request(
                &site,
                "play",
                &json!({"id":"https://example.invalid/a.m3u8?token=x","flag":"line"}),
                1
            )
            .unwrap()["parse"],
            0
        );
        assert_eq!(
            request(
                &site,
                "play",
                &json!({"id":"https://example.invalid/watch/123.html","flag":"vip"}),
                1
            )
            .unwrap()["parse"],
            1
        );
    }
}
