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
fn public_page(url: reqwest::Url) -> Result<(String, String), String> {
    let response = client()?
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(request_error)?;
    let (bytes, base, kind, _) = response_data(response, 8 * 1024 * 1024)?;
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
pub(super) fn discover(source: &Value) -> Result<Vec<(String, String)>, String> {
    let Ok(mut home) = reqwest::Url::parse(field(source, "bookSourceUrl")) else {
        return Ok(vec![]);
    };
    if !same_site(&home, &home) {
        return Ok(vec![]);
    }
    home.set_query(None);
    home.set_fragment(None);
    home.set_path("/");
    let mut fallback = vec![];
    let mut failure = None;
    let mut reached = false;
    for url in desktop_host(home.clone()).into_iter().chain([home.clone()]) {
        let (text, base) = match public_page(url) {
            Ok(page) => page,
            Err(error) => {
                failure = Some(error);
                continue;
            }
        };
        let Ok(base) = reqwest::Url::parse(&base) else {
            continue;
        };
        if !same_site(&home, &base) {
            continue;
        }
        reached = true;
        if text.is_empty() {
            continue;
        }
        let entries = navigation(&base, &text);
        if !entries.is_empty() {
            return Ok(entries);
        }
        if !auto_books(source, &base, &text).is_empty() {
            fallback.push((tr("首页").into(), format!("auto:{base}")));
            break;
        }
    }
    if !reached && let Some(error) = failure {
        return Err(error);
    }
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
    if !same_site(&home, &url) {
        return Ok(vec![]);
    }
    let (text, base) = public_page(url)?;
    let base = parse(&base)?;
    if !same_site(&home, &base) {
        return Ok(vec![]);
    }
    Ok(auto_books(source, &base, &text))
}

pub(super) fn auto_books(source: &Value, base: &reqwest::Url, text: &str) -> Vec<Book> {
    static BOOK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
        r"(?i)^/(?:(?:book|detail|info|novel|article|shu|books|txt|bookinfo|shuku|xiaoshuo|xs|b)[/_-]|[0-9]+[/_])?([0-9]+)(?:\.s?html?|/)?$").unwrap()
    });
    let html = Html::parse_document(text);
    let images = Selector::parse("img").unwrap();
    let fields = Selector::parse(".c_tag .c_label").unwrap();
    let authors =
        Selector::parse(".author,.writer,.s2 ~ .s4,.s5 a[href*='/author/'],[class*='book-author'] a,a[href*='/userInfo/']").unwrap();
    let mut ids = std::collections::HashMap::<String, usize>::new();
    let mut books = Vec::<Book>::new();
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
        if cap[1].trim_start_matches('0').is_empty() {
            continue;
        }
        let img = a.select(&images).next();
        let text = a.text().collect::<String>();
        let title = a
            .value()
            .attr("title")
            .or_else(|| img?.value().attr("alt"))
            .unwrap_or(&text)
            .trim();
        if title.is_empty()
            || title.chars().count() > 80
            || title.chars().all(|c| c.is_ascii_digit())
            || matches!(title, "点击阅读" | "立即阅读" | "开始阅读" | "查看详情")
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
        if let Some(&i) = ids.get(&cap[1]) {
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
        ids.insert(cap[1].to_owned(), books.len());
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

pub(super) fn categories(source: &Value) -> Vec<(String, String)> {
    let Ok(url) = reqwest::Url::parse(field(source, "bookSourceUrl")) else {
        return vec![];
    };
    match url.host_str() {
        Some("xxsy.net" | "www.xxsy.net" | "m.xxsy.net") => [
            ("全部作品", "search"),
            ("排行", "rank"),
            ("完本", "rank/finish"),
            ("古代言情", "category/1.html"),
            ("现代言情", "category/2.html"),
            ("玄幻仙侠", "category/3.html"),
            ("浪漫青春", "category/6.html"),
            ("悬疑", "category/5.html"),
        ]
        .into_iter()
        .map(|(name, path)| (name.into(), format!("builtin:https://www.xxsy.net/{path}")))
        .collect(),
        Some("biquge34.com" | "www.biquge34.com" | "m.biquge34.com") => [
            "玄幻", "重生", "都市", "军史", "网游", "科幻", "灵异", "言情",
        ]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            (
                name.into(),
                format!("builtin:https://www.biquge34.com/list/{}/", index + 1) + "{{page}}/",
            )
        })
        .collect(),
        _ => vec![],
    }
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
    let (text, base) = fetch(&Value::Null, url, url, "", page)?;
    Ok(parse(source, &base, &text))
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
    use super::*;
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
            vec![("书,]库".to_owned(), "/list?q=,}".to_owned())]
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
        assert_eq!(entries.len(), 8);
        assert_eq!(
            category_web_url("https://www.xxsy.net", &entries[0].1).unwrap(),
            "https://www.xxsy.net/search"
        );
        source["exploreUrl"] = "我的分类::/custom".into();
        assert_eq!(super::super::categories(&source).unwrap()[0].1, "/custom");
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
