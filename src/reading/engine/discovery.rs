use super::*;

// Navigation links are data, never executable source rules.
fn site(url: &reqwest::Url) -> Option<&str> {
    let host = url.host_str()?;
    Some(
        host.strip_prefix("www.")
            .or_else(|| host.strip_prefix("m."))
            .unwrap_or(host),
    )
}
fn same_site(base: &reqwest::Url, url: &reqwest::Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none()
        && site(base) == site(url)
        && base.port() == url.port()
}

// Only a successful, public homepage response may establish a new site.
// Keep the original source key and remember only links actually found on it.
type Redirects = std::collections::HashMap<String, HashSet<String>>;
static REDIRECTS: std::sync::LazyLock<std::sync::Mutex<Redirects>> =
    std::sync::LazyLock::new(Default::default);

pub(super) fn public_headers(value: &Value) -> bool {
    let parsed;
    let headers = match value {
        Value::Null => return true,
        Value::String(s) if s.trim().is_empty() => return true,
        Value::String(s) => {
            let Ok(map) = serde_json::from_str::<Value>(s) else {
                return false;
            };
            parsed = map;
            &parsed
        }
        other => other,
    };
    headers.as_object().is_some_and(|map| {
        map.iter()
            .all(|(key, v)| {
                let name = key.to_ascii_lowercase();
                (public_header_name(&name) || route_context_header(&name)) && v.is_string()
            })
    })
}

fn public_landing(source: &Value, home: &reqwest::Url, base: &reqwest::Url) -> bool {
    (same_site(home, base) && !(home.scheme() == "https" && base.scheme() == "http"))
        || ((base.scheme() == "https" || home.scheme() == "http" && base.scheme() == "http")
            && base.port().is_none()
            && base
                .domain()
                .is_some_and(|s| s.contains('.') && !s.ends_with(".localhost"))
            && base.username().is_empty()
            && base.password().is_none()
            && public_headers(&source["header"]))
}

pub(super) fn redirected_site(source: &Value, target: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(target) else {
        return false;
    };
    REDIRECTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(field(source, "bookSourceUrl"))
        .is_some_and(|links| {
            links.iter().any(|link| {
                reqwest::Url::parse(link).is_ok_and(|base| base.origin() == url.origin())
            })
        })
}

fn remember_categories(source: &Value, home: &reqwest::Url, entries: &[(String, String)]) {
    let links: HashSet<_> = entries
        .iter()
        .filter_map(|(_, spec)| spec.strip_prefix("auto:"))
        .filter(|raw| reqwest::Url::parse(raw).is_ok_and(|url| !same_site(home, &url)))
        .map(str::to_owned)
        .collect();
    let key = field(source, "bookSourceUrl");
    let mut known = REDIRECTS.lock().unwrap_or_else(|e| e.into_inner());
    if links.is_empty() {
        known.remove(key);
    } else {
        known.insert(key.into(), links);
    }
}
fn public_race(source: &Value, home: &reqwest::Url) -> Result<PageRace, String> {
    if super::super::script::source_route(source) != 0 && public_hosts(source, home).is_none() {
        return Err(tr("此请求无法安全切换固定站点，请使用自动模式").into());
    }
    super::super::script::request(source, home.as_str(), "", 1);
    let client = source_client(source)?;
    let mut requests = Vec::new();
    for (index, url) in public_hosts(source, home).map(Vec::from)
        .unwrap_or_else(|| vec![home.clone()]).into_iter().enumerate() {
        if !route_indices(source, vec![0, 1, 2]).contains(&index) { continue; }
        requests.push((index, client.get(url).header(reqwest::header::USER_AGENT, if index == 2 { MOBILE_AGENT } else { DESKTOP_AGENT })
            .build().map_err(request_error)?));
    }
    Ok(PageRace::new(client, requests, false))
}
fn public_page(data: PageData) -> Result<(String, String), String> {
    let (bytes, base, kind, _) = data;
    let text = decode_response(&bytes, &kind)?;
    if kind.to_ascii_lowercase().contains("json")
        || !text
            .trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n'])
            .starts_with('<')
    {
        return Ok((String::new(), base));
    }
    Ok((text, base))
}
fn route_failure(source: &Value, home: &reqwest::Url, index: usize, error: &str) -> String {
    let urls = public_hosts(source, home).map(Vec::from).unwrap_or_else(|| vec![home.clone()]);
    let label = urls.get(index).and_then(|u| u.host_str()).unwrap_or_default();
    format!("{label} · {error}")
}
pub(super) fn discover(source: &Value) -> Result<Vec<(String, String)>, String> {
    let Ok(mut home) = reqwest::Url::parse(field(source, "bookSourceUrl")) else {
        return Ok(vec![]);
    };
    if !same_site(&home, &home) {
        return Ok(vec![]);
    }
    let mut fallback = vec![];
    let mut failures = Vec::new();
    let mut reached = false;
    let race = public_race(source, &home)?;
    while let Some((index, result)) = race.next(None)? {
        let (text, base) = match result.and_then(public_page) {
            Ok(page) => page,
            Err(error) => {
                failures.push(route_failure(source, &home, index, &error));
                continue;
            }
        };
        let Ok(base) = reqwest::Url::parse(&base) else {
            continue;
        };
        if !public_landing(source, &home, &base) {
            continue;
        }
        reached = true;
        if text.is_empty() {
            continue;
        }
        let entries = navigation(&base, &text);
        if !entries.is_empty() {
            remember_categories(source, &home, &entries);
            return Ok(entries);
        }
        if !auto_books(source, &base, &text).is_empty() {
            fallback.push((tr("首页").into(), format!("auto:{base}")));
            break;
        }
    }
    if !reached && !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    remember_categories(source, &home, &fallback);
    Ok(fallback)
}

fn navigation(base: &reqwest::Url, text: &str) -> Vec<(String, String)> {
    static CATEGORY: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
        r"(?i)^/(categories|category|class|sort|list|fenlei|rank|top|wanben|quanben|shuku|books|type)(?:[./_0-9-]|$)").unwrap()
    });
    static LABEL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
        r"^(玄幻|奇幻|武侠|仙侠|修真|都市|现代|言情|军事|历史|科幻|游戏|网游|竞技|悬疑|侦探|恐怖|灵异|耽美|同人|其它|古代|穿越|女生|男生|现实|奇闻|其他|免费|完本|完结|全本|排行|榜单|书库|全部作品|分类)").unwrap()
    });
    let html = Html::parse_document(text);
    let mut seen = HashSet::new();
    let mut labels = HashSet::new();
    let mut entries = vec![];
    for a in html.select(&Selector::parse("a[href]").unwrap()) {
        let Ok(mut url) = base.join(a.value().attr("href").unwrap()) else {
            continue;
        };
        url.set_fragment(None);
        if !same_site(base, &url) || url == *base || url.path() == "/" && url.query().is_none() {
            continue;
        }
        let title = a.value().attr("title").unwrap_or_default();
        let name = if title.trim().is_empty() {
            a.text().collect::<String>()
        } else {
            title.into()
        };
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > 12
            || name.chars().all(|c| c.is_ascii_digit())
            || !LABEL.is_match(name) && !CATEGORY.is_match(url.path())
            || !CATEGORY.is_match(url.path())
                && !a.ancestors().filter_map(ElementRef::wrap).any(|e| {
                    matches!(e.value().name(), "nav" | "header")
                        || e.value()
                            .id()
                            .is_some_and(|id| id.contains("nav") || id.contains("menu"))
                        || e.value()
                            .classes()
                            .any(|c| c.contains("nav") || c.contains("menu"))
                })
            || matches!(
                name,
                "上一页" | "下一页" | "首页" | "末页" | "登录" | "注册" | "书架"
            )
        {
            continue;
        }
        if seen.insert(url.clone()) && labels.insert(name.to_owned()) {
            entries.push((name.to_owned(), format!("auto:{url}")));
            if entries.len() == 64 {
                break;
            }
        }
    }
    // Prefer genre pages over unfiltered libraries that often require JavaScript.
    entries.sort_by_key(|(name, _)| {
        matches!(
            name.as_str(),
            "书库" | "全部作品" | "分类" | "分类库" | "完本专区"
        )
    });
    entries
}

pub(super) fn auto_listing(source: &Value, raw: &str, page: usize) -> Result<Vec<Book>, String> {
    if page > 1 {
        return Ok(vec![]);
    }
    let parse = |raw: &str| reqwest::Url::parse(raw).map_err(|e| e.to_string());
    let home = parse(field(source, "bookSourceUrl"))?;
    let url = parse(raw)?;
    if !same_site(&home, &url)
        && !(public_landing(source, &home, &url)
            && REDIRECTS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(field(source, "bookSourceUrl"))
                .is_some_and(|links| links.contains(raw)))
    {
        return Ok(vec![]);
    }
    let race = public_race(source, &url)?;
    let mut last = Ok(vec![]);
    let mut failures = Vec::new();
    while let Some((index, result)) = race.next(None)? {
        last = result.and_then(public_page).and_then(|(text, base)| {
            let base = parse(&base)?;
            if !public_landing(source, &url, &base) {
                return Ok(vec![]);
            }
            Ok(auto_books(source, &base, &text))
        });
        if last.as_ref().is_ok_and(|books| !books.is_empty()) {
            break;
        }
        let error = match &last {
            Err(error) => error.clone(),
            Ok(_) => tr("网页已打开，但未匹配到书源规则所需的内容").to_owned(),
        };
        failures.push(route_failure(source, &url, index, &error));
    }
    if last.as_ref().is_ok_and(|books| !books.is_empty()) {
        last
    } else {
        Err(failures.join("\n"))
    }
}

fn matching_category(entries: &[(String, String)], name: &str) -> Option<String> {
    if let Some((_, url)) = entries.iter().find(|(title, _)| title == name) {
        return Some(url.trim_start_matches("auto:").to_owned());
    }
    let matches: Vec<_> = entries.iter().filter(|(title, _)| title.contains(name) || name.contains(title.as_str())).collect();
    if matches.len() == 1 { return Some(matches[0].1.trim_start_matches("auto:").to_owned()); }
    if !matches.is_empty() { return None; }
    // Common top-level genre labels vary between desktop and mobile sites.
    // Never choose a broad alias when that site exposes multiple alternatives.
    let groups: &[&[&str]] = &[
        &["玄幻", "玄幻小说", "玄幻奇幻", "玄幻魔法"],
        &["武侠", "武侠小说", "武侠修真", "武侠仙侠"],
        &["历史", "历史小说", "历史军事", "历史穿越"],
        &["科幻", "科幻小说", "科幻未来", "科幻异能"],
        &["网游", "网游小说", "网游竞技", "网游动漫"],
        &["其他", "其它", "其他类型", "其它类型", "其他小说", "其它小说"],
    ];
    let group = groups.iter().find(|group| group.contains(&name))?;
    let matches: Vec<_> = entries.iter().filter(|(title, _)| group.contains(&title.as_str())).collect();
    (matches.len() == 1).then(|| matches[0].1.trim_start_matches("auto:").to_owned())
}
type SiteNavigation = std::collections::HashMap<String, Vec<(String, String)>>;
static SITE_NAVIGATION: std::sync::LazyLock<std::sync::Mutex<SiteNavigation>> = std::sync::LazyLock::new(Default::default);
static RESOLVED_CATEGORIES: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<(String, String), String>>> = std::sync::LazyLock::new(Default::default);
pub(super) fn resolved_category(source: &str, name: &str) -> Option<String> {
    resolved_category_for_route(source, name, 0)
}
pub(super) fn clear_navigation(source: &str) {
    if let Ok(mut cache) = SITE_NAVIGATION.lock() { cache.retain(|key, _| !key.starts_with(&format!("{source}|"))); }
    if let Ok(mut cache) = RESOLVED_CATEGORIES.lock() { cache.retain(|(key, _), _| key != source); }
}
pub(super) fn resolved_category_for_route(source: &str, name: &str, mode: u8) -> Option<String> {
    let mut fixed_host = None;
    if let Ok(home) = reqwest::Url::parse(source) {
        let hosts = public_hosts(&serde_json::json!({"bookSourceUrl":source}), &home).map(Vec::from).unwrap_or_else(|| vec![home]);
        if (1..=3).contains(&mode) { fixed_host = hosts.get((mode - 1) as usize).and_then(|u| u.host_str()).map(str::to_owned); }
        if let Ok(cache) = SITE_NAVIGATION.lock() {
            for (index, host) in hosts.into_iter().enumerate() {
                if (1..=3).contains(&mode) && index != (mode - 1) as usize { continue; }
                let key = format!("{}|{}", source, host.origin().ascii_serialization());
                if let Some(url) = cache.get(&key).and_then(|entries| matching_category(entries, name)) { return Some(url); }
            }
        }
    }
    RESOLVED_CATEGORIES.lock().ok()?.get(&(source.to_owned(), name.to_owned())).cloned()
        .filter(|url| fixed_host.as_ref().is_none_or(|host| reqwest::Url::parse(url).is_ok_and(|url| url.host_str() == Some(host.as_str()))))
}

pub(super) fn category_listing(source: &Value, name: &str, spec: &str, page: usize) -> Result<Vec<Book>, String> {
    if page > 1 { return Ok(vec![]); }
    let mut home = reqwest::Url::parse(field(source, "bookSourceUrl")).map_err(|e| e.to_string())?;
    let is_home = spec.strip_prefix("auto:").and_then(|s| reqwest::Url::parse(s).ok())
        .is_some_and(|url| url == home);
    super::super::script::request(source, home.as_str(), "", 1);
    let client = source_client(source)?;
    let hosts = public_hosts(source, &home).map(Vec::from).unwrap_or_else(|| vec![home.clone()]);
    if super::super::script::source_route(source) != 0 && hosts.len() != 3 {
        return Err(tr("此请求无法安全切换固定站点，请使用自动模式").into());
    }
    let selected = route_indices(source, vec![0, 1, 2]);
    let requests = hosts.iter().enumerate().filter(|(index, _)| selected.contains(index)).map(|(index, url)| {
        client.get(url.clone()).header(reqwest::header::USER_AGENT, if index == 2 { MOBILE_AGENT } else { DESKTOP_AGENT }).build()
            .map(|r| (index, r)).map_err(request_error)
    }).collect::<Result<Vec<_>, _>>()?;
    let selected_name = name.to_owned();
    let name = name.to_owned();
    let source_key = field(source, "bookSourceUrl").to_owned();
    let race = PageRace::with_fetch(client, requests, move |client, request, stop| {
        let agent = request.headers().get(reqwest::header::USER_AGENT).cloned();
        if is_home { return fetch_page(client, request, false, Some(stop)); }
        let key = format!("{}|{}", source_key, request.url().origin().ascii_serialization());
        let cached = SITE_NAVIGATION.lock().ok().and_then(|cache| cache.get(&key).and_then(|entries| matching_category(entries, &name)));
        let target = if let Some(target) = cached { target } else {
            let data = fetch_page(client, request, false, Some(stop))?;
            let (text, base) = public_page(data)?;
            let base = reqwest::Url::parse(&base).map_err(|e| e.to_string())?;
            let entries = navigation(&base, &text);
            let target = matching_category(&entries, &name).ok_or_else(|| tr("网页已打开，但未匹配到书源规则所需的内容").to_owned())?;
            if let Ok(mut cache) = SITE_NAVIGATION.lock() {
                if cache.len() >= 256 && !cache.contains_key(&key) { cache.clear(); }
                cache.insert(key.clone(), entries);
            }
            target
        };
        if stop.load(Ordering::Relaxed) { return Err(tr("任务已取消").into()); }
        let request = client.get(&target).header(reqwest::header::USER_AGENT, agent.unwrap_or_else(|| reqwest::header::HeaderValue::from_static(DESKTOP_AGENT))).build().map_err(request_error)?;
        let result = fetch_page(client, request, false, Some(stop));
        if result.is_err() {
            if let Ok(mut cache) = SITE_NAVIGATION.lock() { cache.remove(&key); }
        }
        result
    });
    let mut errors = Vec::new();
    while let Some((index, result)) = race.next(None)? {
        let parsed = result.and_then(public_page).and_then(|(text, base)| {
            let base = reqwest::Url::parse(&base).map_err(|e| e.to_string())?;
            if !public_landing(source, &home, &base) { return Err(tr("网页已打开，但未匹配到书源规则所需的内容").into()); }
            let books = auto_books(source, &base, &text);
            if books.is_empty() {
                Err(format!("{}\nURL: {}", tr("网页已打开，但未匹配到书源规则所需的内容"), base))
            } else { Ok((books, base.to_string())) }
        });
        match parsed {
            Ok((books, actual_url)) => {
                if reqwest::Url::parse(&actual_url).is_ok_and(|url| !same_site(&home, &url)) {
                    let mut redirects = REDIRECTS.lock().unwrap_or_else(|e| e.into_inner());
                    redirects.entry(field(source, "bookSourceUrl").to_owned()).or_default().insert(actual_url.clone());
                }
                if let Ok(mut cache) = RESOLVED_CATEGORIES.lock() {
                    if cache.len() >= 256 { cache.clear(); }
                    cache.insert((field(source, "bookSourceUrl").to_owned(), selected_name.clone()), actual_url);
                }
                return Ok(books);
            }
            Err(error) => {
                // Keep a real navigation address available for browser inspection
                // even when the book-list heuristic cannot parse that page.
                errors.push(route_failure(source, &home, index, &error));
            }
        }
    }
    Err(errors.join("\n"))
}

pub(super) fn auto_books(source: &Value, base: &reqwest::Url, text: &str) -> Vec<Book> {
    static ATTRIBUTE_FRAGMENT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"^\s*["']?\s*(?:width|height|alt|src)\s*="#).unwrap());
    static ALT_TEXT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"(?:^|\s)alt\s*=\s*["']([^"']+)["']"#).unwrap());
    static BOOK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
        r"(?i)^/(?:(?:book|novel|detail|bookinfo)/([a-z0-9]{1,64})/|(?:(?:book|detail|info|novel|article|shu|books|txt|bookinfo|shuku|xiaoshuo|xs|b)[/_-]|[0-9]+[/_])?([0-9]+)(?:\.s?html?|/)?)$").unwrap()
    });
    let html = Html::parse_document(text);
    let images = Selector::parse("img").unwrap();
    let fields = Selector::parse(".c_tag .c_label").unwrap();
    let authors =
        Selector::parse(".author,.writer,.bookAuthor,.book-author,.s2 ~ .s4,.s5 a[href*='/author/'],[class*='book-author'] a,a[href*='/userInfo/']").unwrap();
    let mut ids = std::collections::HashMap::<String, usize>::new();
    let mut books = Vec::<Book>::new();
    let mut image_titles = HashSet::new();
    for a in html.select(&Selector::parse("a[href]").unwrap()) {
        let Ok(url) = base.join(a.value().attr("href").unwrap()) else {
            continue;
        };
        if !same_site(base, &url) {
            continue;
        }
        let Some(cap) = BOOK.captures(url.path()) else {
            continue;
        };
        let id = cap.get(1).or_else(|| cap.get(2)).unwrap().as_str();
        if id.trim_start_matches('0').is_empty()
            || matches!(
                id.to_ascii_lowercase().as_str(),
                "index"
                    | "list"
                    | "search"
                    | "rank"
                    | "category"
                    | "all"
                    | "new"
                    | "top"
                    | "sort"
                    | "login"
                    | "bookshelf"
            )
        {
            continue;
        }
        let img = a.select(&images).next();
        let text = a.text().collect::<String>();
        let attribute_fragment = ATTRIBUTE_FRAGMENT.is_match(&text);
        let named = a.select(&Selector::parse(".bookName,.book-name,.book-title").unwrap())
            .map(plain).find(|s| !s.trim().is_empty())
            .or_else(|| a.attr("title").filter(|s| !s.trim().is_empty() && !s.contains("最新章节") && !s.contains("最新章節")).map(|s| s.trim().to_owned()));
        let title = if let Some(title) = named {
            title
        } else if attribute_fragment {
            img.and_then(|i| i.attr("alt")).or_else(|| a.attr("title")).map(str::to_owned)
                .or_else(|| ALT_TEXT.captures(&text).map(|c| c[1].to_owned()))
                .unwrap_or_default()
        } else if text.trim().is_empty() {
            img.and_then(|i| i.value().attr("alt"))
                .or_else(|| a.value().attr("title"))
                .filter(|value| !value.trim().is_empty())
                .or_else(|| ids.get(id).map(|&i| books[i].title.as_str()))
                .unwrap_or_default()
                .trim()
                .to_owned()
        } else {
            text.trim().to_owned()
        };
        if title.is_empty()
            || title.chars().count() > 80
            || title.chars().all(|c| c.is_ascii_digit())
            || matches!(title.as_str(), "点击阅读" | "立即阅读" | "开始阅读" | "查看详情")
        {
            continue;
        }
        let cover = img
            .and_then(|img| {
                ["data-src", "data-original", "src"]
                    .iter()
                    .find_map(|attr| absolute(base.as_str(), img.value().attr(*attr)?).ok())
            })
            .unwrap_or_default();
        if let Some(&i) = ids.get(id) {
            if image_titles.contains(id) && img.is_none() && !attribute_fragment {
                books[i].title = title;
                image_titles.remove(id);
            }
            if books[i].cover.is_empty() {
                books[i].cover = cover;
            }
            continue;
        }
        let author = a
            .ancestors()
            .filter_map(ElementRef::wrap)
            .take(4)
            .find(|e| {
                matches!(e.value().name(), "li" | "dd" | "tr" | "article")
                    || e.value()
                        .classes()
                        .any(|s| s == "c_row" || s.contains("book") || s.contains("item"))
            })
            .and_then(|row| {
                row.select(&authors)
                    .map(|n| n.text().collect::<String>())
                    .find(|v| !v.trim().is_empty())
                    .or_else(|| {
                        let label = row.select(&fields).find(|label| {
                            plain(*label).trim_end_matches([':', '：']).trim() == "作者"
                        })?;
                        let value = label.next_siblings().find_map(ElementRef::wrap)?;
                        value
                            .value()
                            .classes()
                            .any(|c| c == "c_value")
                            .then(|| plain(value))
                    })
            })
            .unwrap_or_default();
        ids.insert(id.to_owned(), books.len());
        if img.is_some() || attribute_fragment { image_titles.insert(id.to_owned()); }
        books.push(Book {
            title: title.into(),
            author: author.trim().into(),
            cover,
            url: url.into(),
            source: field(source, "bookSourceUrl").into(),
            ..Default::default()
        });
        if books.len() >= 500 {
            break;
        }
    }
    books
}

#[derive(Deserialize)]
struct StaticCategories {
    base: String,
    entries: Vec<(String, String)>,
}
// Explicit fallback rules remain data, separate from live navigation discovery.
pub(super) fn categories(source: &Value) -> Vec<(String, String)> {
    static RULES: std::sync::LazyLock<std::collections::HashMap<String, StaticCategories>> =
        std::sync::LazyLock::new(|| serde_json::from_str(include_str!("static_categories.json")).expect("bundled category rules"));
    let Ok(url) = reqwest::Url::parse(field(source, "bookSourceUrl")) else { return vec![]; };
    let Some(host) = url.domain() else { return vec![]; };
    let host = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(host);
    let Some(rule) = RULES.get(host) else { return vec![]; };
    rule.entries.iter().map(|(name, path)| (name.clone(), format!("builtin:{}{}", rule.base, path))).collect()
}
pub(super) fn listing(source: &Value, spec: &str, page: usize) -> Result<Vec<Book>, String> {
    if !categories(source).iter().any(|(_, url)| url == spec) {
        return Err(tr("此源未提供可用的静态分类或榜单").into());
    }
    let url = &spec["builtin:".len()..];
    if page > 1 && !url.contains("{{page}}") {
        return Ok(vec![]);
    }
    // Public navigation must not forward private headers from the imported source.
    let origin = serde_json::json!({"bookSourceUrl":field(source,"bookSourceUrl")});
    read_page(&origin, url, url, "", page, |text, base, desktop| {
        let books = parse(source, &base, &text);
        if desktop && books.is_empty() {
            return Err(String::new());
        }
        Ok(books)
    })
}

fn parse(source: &Value, base: &str, text: &str) -> Vec<Book> {
    let html = Html::parse_document(text);
    let Some(host) = reqwest::Url::parse(base)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
    else {
        return vec![];
    };
    let bq = matches!(host.as_str(), "www.biquge34.com" | "biquge34.com");
    let links = Selector::parse("a[href]").unwrap();
    let authors = Selector::parse(if bq {
        "td:nth-child(4)"
    } else {
        ".author,.piao"
    })
    .unwrap();
    let images = Selector::parse("img[src]").unwrap();
    let mut seen = HashSet::new();
    let mut books = Vec::new();
    for a in html.select(&links) {
        let Ok(url) = absolute(base, a.value().attr("href").unwrap()) else {
            continue;
        };
        let Ok(parsed) = reqwest::Url::parse(&url) else {
            continue;
        };
        if parsed.host_str() != Some(&host) {
            continue;
        }
        let path = parsed.path().trim_end_matches('/');
        let id = if bq {
            path.strip_prefix("/article/")
        } else {
            path.strip_prefix("/book/")
                .or_else(|| path.strip_prefix("/info/")?.strip_suffix(".html"))
        };
        let Some(id) = id.filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        let title = a
            .value()
            .attr("title")
            .filter(|t| !t.is_empty())
            .or_else(|| a.text().find(|s| !s.trim().is_empty()))
            .unwrap_or_default()
            .trim();
        if title.is_empty() || !seen.insert(id.to_owned()) {
            continue;
        }
        let row = a
            .ancestors()
            .filter_map(scraper::ElementRef::wrap)
            .find(|el| matches!(el.value().name(), "tr" | "dd" | "li"));
        let author = row
            .and_then(|r| r.select(&authors).next())
            .map(|n| n.text().collect::<String>().trim().to_owned())
            .unwrap_or_default();
        let cover = a
            .select(&images)
            .next()
            .and_then(|img| absolute(base, img.value().attr("src")?).ok())
            .unwrap_or_default();
        books.push(Book {
            source: field(source, "bookSourceUrl").into(),
            title: title.into(),
            author,
            cover,
            url,
            ..Default::default()
        });
        if books.len() == 500 {
            break;
        }
    }
    books
}

#[cfg(test)]
mod tests {
    #[test]
    fn malformed_image_attributes_do_not_become_book_titles() {
        let base = reqwest::Url::parse("https://www.heiyan.com/").unwrap();
        let html = r#"<a href="/book/139053"><img src="https://img.example.org/cover.jpg" />" width="120" height="168" alt="正确书名"/> </a><a href="/book/139053">正确书名完整版</a>"#;
        let books = auto_books(&Value::Null, &base, html);
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].title, "正确书名完整版");
        assert_eq!(books[0].cover, "https://img.example.org/cover.jpg");
    }
    #[test]
    fn ranking_card_separates_title_author_and_rank() {
        let base = reqwest::Url::parse("https://www.example.org/").unwrap();
        let html = r#"<li><a href="/book/73562.html" title="示例小说"><span>1</span><img src="/cover.jpg"><div class="bookName">示例小说</div><div class="bookType">其他类型</div><div class="bookAuthor">示例作者</div></a></li><li><a href="/book/73168.html" title="第二本"><span>2</span>第二本</a></li>"#;
        let books = auto_books(&Value::Null, &base, html);
        assert_eq!(books[0].title, "示例小说");
        assert_eq!(books[0].author, "示例作者");
        assert_eq!(books[1].title, "第二本");
    }
    #[test]
    #[ignore = "explicit live diagnostic: requires UYV_READING_PROJECT and network"]
    fn live_yiqu_navigation_and_category_books() {
        let project = std::path::PathBuf::from(std::env::var_os("UYV_READING_PROJECT").expect("set UYV_READING_PROJECT"));
        let root = crate::reading::library::root(&project);
        let source = serde_json::json!({"bookSourceName":"Live diagnostic", "bookSourceUrl":"https://www.yiqushuku.com/", "autoDiscover":true});
        crate::reading::script::worker(root, std::sync::Arc::new(AtomicBool::new(false)));
        eprintln!("expiry setting enabled={}", crate::reading::script::allows_expired_certificate(&source));
        let response = source_client(&source).unwrap().get("https://www.yiqushuku.com/").header(reqwest::header::USER_AGENT, DESKTOP_AGENT).send().map_err(request_error).and_then(checked_page).unwrap();
        let data = response_data(response, 8 * 1024 * 1024).unwrap();
        eprintln!("homepage bytes={} content_type={} final_url={}", data.0.len(), data.2, data.1);
        let (text, base) = public_page(data).unwrap();
        let base = reqwest::Url::parse(&base).unwrap();
        let direct = navigation(&base, &text);
        eprintln!("direct navigation entries={}", direct.len());
        assert!(!direct.is_empty(), "real homepage navigation was not detected");
        let entries = super::super::categories(&source).unwrap();
        eprintln!("application category entries={}", entries.len());
        let (name, spec) = entries.iter().find(|(name, _)| matches!(name.as_str(), "玄幻奇幻" | "玄幻魔法")).expect("genre missing");
        eprintln!("selected category={} discovered_url={}", name, spec);
        let books = category_listing(&source, name, spec, 1).unwrap();
        eprintln!("category books={}", books.len());
        assert!(!books.is_empty());
    }
    #[test]
    fn desktop_mobile_genre_aliases_require_unique_site_matches() {
        let mobile = vec![("玄幻魔法".into(), "auto:https://m.example.org/sort/1_1/".into())];
        assert_eq!(matching_category(&mobile, "玄幻奇幻").as_deref(), Some("https://m.example.org/sort/1_1/"));
        let ambiguous = vec![("玄幻魔法".into(), "auto:https://example.org/a".into()), ("玄幻小说".into(), "auto:https://example.org/b".into())];
        assert!(matching_category(&ambiguous, "玄幻奇幻").is_none());
    }
    #[test]
    fn discovered_navigation_enables_browser_without_waiting_for_books() {
        let source = "https://m.navigation-only.example";
        let home = reqwest::Url::parse("https://www.navigation-only.example/").unwrap();
        let entries = navigation(&home, r#"<nav><a href="/xuanhuan/1.html">玄幻奇幻</a></nav>"#);
        let key = format!("{}|{}", source, home.origin().ascii_serialization());
        SITE_NAVIGATION.lock().unwrap().insert(key.clone(), entries);
        assert_eq!(resolved_category(source, "玄幻奇幻").as_deref(), Some("https://www.navigation-only.example/xuanhuan/1.html"));
        SITE_NAVIGATION.lock().unwrap().remove(&key);
    }
    #[test]
    fn qimao_home_book_links_are_not_confused_with_category_links() {
        let base = reqwest::Url::parse("https://www.qimao.com/").unwrap();
        let books = auto_books(&Value::Null, &base, r#"<a href="/shuku/0-a-a-a-a-a-a-click-1/">女生原创</a><a href="/shuku/1879266/">示例小说</a><a href="/shuku/1879266/">示例小说</a>"#);
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].url, "https://www.qimao.com/shuku/1879266/");
    }
    #[test]
    fn browser_category_uses_loaded_url_instead_of_rewriting_mobile_path() {
        let source = "https://m.category-browser-test.example";
        assert!(super::super::category_address(source, "武侠修真", "/sort/2_1/").is_none());
        let key = (source.to_owned(), "武侠修真".to_owned());
        RESOLVED_CATEGORIES.lock().unwrap().insert(key.clone(), "https://www.category-browser-test.example/wuxia/1.html".into());
        assert_eq!(super::super::category_address(source, "武侠修真", "/sort/2_1/").as_deref(), Some("https://www.category-browser-test.example/wuxia/1.html"));
        assert!(super::super::category_address(source, "玄幻奇幻", "/sort/1_1/").is_none());
        RESOLVED_CATEGORIES.lock().unwrap().remove(&key);
    }
    #[test]
    fn each_site_resolves_its_own_category_path_and_rejects_ambiguous_matches() {
        let desktop = navigation(&reqwest::Url::parse("https://www.yiqushuku.com/").unwrap(), r#"<nav><a href="/xuanhuan/1.html">玄幻奇幻</a></nav>"#);
        let mobile = navigation(&reqwest::Url::parse("https://m.yiqushuku.com/").unwrap(), r#"<nav><a href="/sort/1_1/">玄幻奇幻</a></nav>"#);
        assert_eq!(matching_category(&desktop, "玄幻奇幻").as_deref(), Some("https://www.yiqushuku.com/xuanhuan/1.html"));
        assert_eq!(matching_category(&mobile, "玄幻奇幻").as_deref(), Some("https://m.yiqushuku.com/sort/1_1/"));
        assert!(matching_category(&desktop, "不存在").is_none());
        let ambiguous = vec![("都市言情".into(), "auto:https://example.org/a".into()), ("古代言情".into(), "auto:https://example.org/b".into())];
        assert!(matching_category(&ambiguous, "言情").is_none());
    }
    #[test]
    fn yiqu_numeric_book_paths_are_detected_in_category_page() {
        let source = serde_json::json!({"bookSourceUrl":"https://m.yiqushuku.com"});
        let base = reqwest::Url::parse("https://www.yiqushuku.com/xuanhuan/1.html").unwrap();
        let html = r#"<nav><a href="/xuanhuan/1.html">玄幻奇幻</a></nav><dl><dt><a href="https://www.yiqushuku.com/147/147402/">示例小说</a></dt><dd><a href="https://www.yiqushuku.com/147/147402/"><img src="https://img.yiqushuku.com/image/147/147402/147402s.jpg"></a></dd></dl>"#;
        let books = auto_books(&source, &base, html);
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].url, "https://www.yiqushuku.com/147/147402/");
        assert_eq!(books[0].source, "https://m.yiqushuku.com");
        assert!(!books[0].cover.is_empty());
    }
    #[test]
    fn live_desktop_navigation_uses_current_genre_links() {
        let home = reqwest::Url::parse("https://www.yiqushuku.com/").unwrap();
        let entries = navigation(&home, r#"<div class="nav"><a href="/">首页</a><a href="/xuanhuan/1.html">玄幻奇幻</a><a href="/wuxia/1.html">武侠修真</a></div>"#);
        assert_eq!(entries[0].1, "auto:https://www.yiqushuku.com/xuanhuan/1.html");
        assert!(entries.iter().all(|(_, url)| !url.contains("/sort/")));
    }
    use super::*;
    #[test]
    fn alphabetic_book_ids_use_visible_titles() {
        let base = reqwest::Url::parse("https://example.org/fenlei/1/1/").unwrap();
        let books = auto_books(
            &Value::Null,
            &base,
            r#"<a href="/book/rvejfh/" title="最新章节：第十章">凡尘飞仙</a><a href="/book/rvejfh/1.html">第一章</a><a href="/book/list/">目录</a><a href="/book/rvejfh/">重复</a>"#,
        );
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].title, "凡尘飞仙");
        assert!(public_headers(&Value::String(
            r#"{"User-Agent":"Desktop"}"#.into()
        )));
    }
    #[test]
    fn redirected_home_uses_new_site_and_preserves_source_identity() {
        let source = serde_json::json!({"bookSourceUrl":"http://m.old.example"});
        let home = reqwest::Url::parse("http://m.old.example/").unwrap();
        let base = reqwest::Url::parse("https://www.new.example/").unwrap();
        assert!(public_landing(&source, &home, &base));
        assert!(!public_landing(
            &serde_json::json!({"header":{"Cookie":"private"}}),
            &home,
            &base
        ));
        let entries = navigation(
            &base,
            r#"<div class="nav"><a href="/fantasy/">玄幻小说</a><a href="https://third.example/other">都市小说</a></div>"#,
        );
        assert_eq!(
            entries,
            vec![(
                "玄幻小说".into(),
                "auto:https://www.new.example/fantasy/".into()
            )]
        );
        remember_categories(&source, &home, &entries);
        let books = auto_books(&source, &base, r#"<a href="/8_8187/">测试作品</a>"#);
        assert_eq!(books[0].url, "https://www.new.example/8_8187/");
        assert_eq!(books[0].source, "http://m.old.example");
        remember_categories(&source, &home, &[]);
    }
    #[test]
    fn public_http_redirect_uses_observed_site_without_https_downgrade() {
        let source = serde_json::json!({"bookSourceUrl":"http://wap.old.example/", "header":{"User-Agent":"Mobile"}});
        let home = reqwest::Url::parse("http://wap.old.example/").unwrap();
        let actual = reqwest::Url::parse("http://wap.new.example/").unwrap();
        assert!(public_landing(&source, &home, &actual));
        let books = auto_books(&source, &actual, r#"<a href="/info-220996/">示例小说</a>"#);
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].url, "http://wap.new.example/info-220996/");
        assert_eq!(books[0].source, "http://wap.old.example/");
        assert!(!public_landing(&source, &reqwest::Url::parse("https://wap.old.example/").unwrap(), &actual));
        assert!(!public_landing(&serde_json::json!({"header":{"Cookie":"private"}}), &home, &actual));
    }
    #[test]
    fn public_migration_accepts_browser_context_but_not_authorization() {
        let home = reqwest::Url::parse("https://m.old.example/").unwrap();
        let actual = reqwest::Url::parse("https://m.new.example/").unwrap();
        let source = serde_json::json!({"bookSourceUrl":home.as_str(),"header":{"Referer":home.as_str(),"User-Agent":"Mobile","sec-ch-ua-platform":"Android"}});
        assert!(public_headers(&source["header"]));
        assert!(public_landing(&source, &home, &actual));
        for key in ["Cookie", "Authorization", "X-Api-Key", "X-Signature"] {
            let mut private = source.clone();
            private["header"][key] = "private".into();
            assert!(!public_headers(&private["header"]));
            assert!(!public_landing(&private, &home, &actual));
        }
    }
    #[test]
    fn desktop_category_preserves_book_link_and_author_for_mobile_source() {
        let base = reqwest::Url::parse("https://m.example.org/sort/1/1.html").unwrap();
        let books = auto_books(
            &Value::Null,
            &base,
            r#"<div class="c_row cf">
            <a href="https://www.example.org/book/104285"><img alt="作品"/></a>
            <a href="https://www.example.org/index/104285">目录</a>
            <a href="https://www.example.org/book/104285">作品</a>
            <a href="https://www.example.org/book/104285/12.html">第一章</a>
            <div class="c_tag"><span class="c_label">作者：</span> <span class="c_value">甲</span></div></div>"#,
        );
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].url, "https://www.example.org/book/104285");
        assert_eq!(books[0].author, "甲");
    }
    #[test]
    fn inferred_navigation_and_book_cards() {
        let base = reqwest::Url::parse("https://www.zongheng.com/").unwrap();
        let entries = navigation(
            &base,
            r#"<a href="/books">书库</a><a href="/categories?cateFineId=8101" title="玄幻奇幻"></a><a href="/rank?nav=default">排行榜</a><a href="https://other.test/list">都市</a><a href="/login">登录</a>"#,
        );
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].0, "玄幻奇幻");
        assert_eq!(
            category_web_url("https://m.zongheng.com/", "").unwrap(),
            "https://www.zongheng.com/"
        );
        let source = serde_json::json!({"bookSourceUrl":"https://m.zongheng.com/"});
        let books = auto_books(
            &source,
            &base,
            r#"<a href="/detail/123" title="甲"></a><a href="/book/123.html">甲</a><a href="/book/123/1.html">第一章</a><a href="/detail/456">乙</a>"#,
        );
        assert_eq!(books.len(), 2);
        assert_eq!(books[0].source, "https://m.zongheng.com/");
    }
    #[test]
    fn empty_featured_area_uses_book_rows() {
        let base = reqwest::Url::parse("https://example.org/fenlei/1_1/").unwrap();
        let books = auto_books(
            &Value::Null,
            &base,
            r#"<a href="/article/0/" title="..."></a><li><span class="s2"><a href="/article/123/">甲</a></span><a href="/article/123/456.html">第一章</a><span class="s4">作者</span></li><a href="/read/987.html">标签</a>"#,
        );
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].author, "作者");
    }
    #[test]
    fn legacy_menu_and_numbered_titles() {
        let base = reqwest::Url::parse("https://example.org/").unwrap();
        let entries = navigation(
            &base,
            r#"<div id="nav"><a href="/xuanhuan/">玄幻魔法</a><a href="/zhentan/">侦探推理</a><a href="/login">登录</a><a href="/history">轨迹</a></div>"#,
        );
        assert_eq!(entries.len(), 2);
        let books = auto_books(
            &Value::Null,
            &base,
            r#"<a href="/12_123/">甲</a><a href="/12_123/456.html">第1章</a>"#,
        );
        assert_eq!(books.len(), 1);
    }
    #[test]
    fn api_keeps_configured_categories_and_literal_commas() {
        let source = serde_json::json!({"bookSourceUrl":"https://api.example.org/","exploreUrl":r#"[{"title":"书,]库","url":"/list?q=,}",},]"#});
        assert_eq!(
            super::super::categories(&source).unwrap(),
            vec![(tr("主页").to_owned(), "auto:https://api.example.org/".to_owned()), ("书,]库".to_owned(), "/list?q=,}".to_owned())]
        );
        assert_eq!(
            category_web_url("https://api.example.org/", "/list").unwrap(),
            "https://api.example.org/list"
        );
    }
    #[test]
    fn missing_categories_only() {
        let mut source = serde_json::json!({"bookSourceUrl":"https://www.xxsy.net"});
        let entries = super::super::categories(&source).unwrap();
        assert_eq!(entries.len(), 9);
        assert_eq!(entries[0].1, "auto:https://www.xxsy.net/");
        assert_eq!(
            category_web_url("https://www.xxsy.net", &entries[1].1).unwrap(),
            "https://www.xxsy.net/search"
        );
        source["exploreUrl"] = "我的分类::/custom".into();
        assert_eq!(super::super::categories(&source).unwrap()[1].1, "/custom");
        let books = parse(
            &source,
            "https://www.xxsy.net/",
            r#"<dd><span class="author">作者</span><a href="/book/1">甲</a></dd><a href="/info/2.html">乙</a><a href="/book/1">甲</a>"#,
        );
        assert_eq!(books.len(), 2);
        assert_eq!(books[0].author, "作者");
    }
    #[test]
    fn book_links_exclude_latest_chapter() {
        let source = serde_json::json!({"bookSourceUrl":"https://biquge34.com/"});
        assert_eq!(categories(&source).len(), 8);
        let books = parse(
            &source,
            "https://www.biquge34.com/",
            r#"<table><tr><td>玄幻</td><td><a href="/article/123/">甲</a></td><td><a href="/article/123/45.html">章</a></td><td>作者</td></tr></table>"#,
        );
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].author, "作者");
        assert_eq!(books[0].source, "https://biquge34.com/");
    }
}
