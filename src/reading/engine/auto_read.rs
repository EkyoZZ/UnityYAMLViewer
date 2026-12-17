//! Bounded discovery for ordinary public HTML books without imported rules.
use super::*;

fn same_book(root: &reqwest::Url, target: &reqwest::Url) -> bool {
    fn identity(url: &reqwest::Url) -> Option<&str> {
        static PREFIXED_BOOK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
            regex::Regex::new(r"^/(?:info|bookinfo|book|novel|wapbook)[_-](\d+)(?:-\d+)?(?:_\d+)?(?:/|\.html?)?$").unwrap());
        if let Some(cap) = PREFIXED_BOOK.captures(url.path()) { return cap.get(1).map(|m| m.as_str()); }
        let path = url.path().trim_end_matches('/');
        for prefix in ["/book/", "/chapter/", "/chapterlist/"] {
            if let Some(path) = path.strip_prefix(prefix) {
                let book = path.split('/').next()?;
                let book = book.strip_suffix(".html").unwrap_or(book);
                if !book.is_empty() && book.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')) { return Some(book); }
            }
        }
        let directory = if path.ends_with(".html") { path.rsplit_once('/')?.0 } else { path };
        directory.rsplit('/').find_map(|s| {
            if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) { return Some(s); }
            let (book, chapter) = s.split_once('-')?;
            (!book.is_empty() && !chapter.is_empty() && book.bytes().chain(chapter.bytes()).all(|b| b.is_ascii_digit())).then_some(book)
        })
    }
    let domain = |u: &reqwest::Url| u.domain().map(|d| d.strip_prefix("www.").or_else(|| d.strip_prefix("m.")).unwrap_or(d).to_owned());
    domain(root).is_some() && domain(root) == domain(target) && root.port() == target.port()
        && root.scheme() == target.scheme() && target.username().is_empty() && target.password().is_none()
        && identity(root).is_some() && identity(root) == identity(target)
}

pub(super) fn catalog_link(base: &str, text: &str) -> Option<String> {
    let root = reqwest::Url::parse(base).ok()?;
    let doc = Html::parse_document(text);
    let mut links = doc.select(&Selector::parse("a[href]").unwrap()).filter_map(|a| {
        let label = plain(a).split_whitespace().collect::<String>();
        let label = label.trim_end_matches(['.', '…', '。']);
        if !matches!(label, "目录" | "目錄" | "作品目录" | "作品目錄" | "章节目录" | "章節目錄" | "全部章节" | "全部章節" | "返回目录" | "返回目錄" | "查看更多章节" | "查看更多章節" | "查看目录" | "查看目錄" | "查看全部章节" | "查看全部章節") { return None; }
        let target = root.join(a.attr("href")?).ok()?;
        (same_book(&root, &target) && target != root && target.fragment().is_none()).then(|| target.to_string())
    }).collect::<HashSet<_>>();
    (links.len() == 1).then(|| links.drain().next().unwrap())
}

// Validate known public URL shapes by their relationship, not by site name.
// Unknown/imported API layouts stay under their explicit source rules.
pub(super) fn valid_catalog_entry(book: &str, chapter: &str) -> bool {
    let Ok(root) = reqwest::Url::parse(book) else { return true; };
    let Some(id) = root.path().trim_end_matches('/').strip_prefix("/book/")
        .or_else(|| root.path().trim_end_matches('/').strip_prefix("/chapterlist/")) else { return true; };
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) { return true; }
    let Ok(target) = root.join(chapter) else { return false; };
    if let Some(path) = target.path().trim_end_matches('/').strip_prefix("/book/")
        && !path.is_empty() && path.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if let Some(path) = target.path().trim_end_matches('/').strip_prefix("/chapter/")
        && let Some((book_id, chapter_id)) = path.split_once('/')
        && !book_id.is_empty() && !chapter_id.is_empty()
        && book_id.bytes().chain(chapter_id.bytes()).all(|b| b.is_ascii_digit()) {
        return same_book(&root, &target);
    }
    true
}

pub(super) fn details(source: &Value, book: &Book) -> Result<Book, String> {
    read_page_with_retry(source, &book.url, &book.url, "", 1, None, |text, _, _, final_url| {
        let doc = Html::parse_document(&text);
        let mut result = book.clone();
        fill_book_metadata(&mut result, &text, final_url);
        for selector in [".cataloginfo h3", "#info h1", ".book-info h1", ".introduce h1"] {
            if let Some(el) = doc.select(&Selector::parse(selector).unwrap()).next() {
                let title = plain(el);
                if !title.is_empty() { result.title = title; break; }
            }
        }
        if let Some(author) = doc.select(&Selector::parse(".cataloginfo a[href*='/author/'], .book-info .author, #info .author").unwrap()).next() {
            result.author = plain(author).trim_start_matches("作者：").trim().to_owned();
        }
        if result.cover.is_empty() {
            if let Some(image) = doc.select(&Selector::parse(".infohead .pic img[src], .book-info img[src], .catalog .pic img[src]").unwrap()).next() {
                result.cover = absolute(final_url, image.attr("src").unwrap_or_default())?;
            }
        }
        result.fetched_url = final_url.to_owned();
        result.toc_url = final_url.to_owned();
        if let Some(link) = catalog_link(final_url, &text) { result.toc_url = link; }
        if !text.contains("<html") || result.title.is_empty() { return Err(tr("未解析到章节目录").into()); }
        Ok(result)
    })
}

fn directory(base: &str, text: &str) -> Option<(Vec<Chapter>, String)> {
    static PREFIXED_CHAPTER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
        regex::Regex::new(r"^/(?:book|novel|wapbook)[_-]\d+-\d+/(?:$)").unwrap());
    let root = reqwest::Url::parse(base).ok()?;
    let doc = Html::parse_document(text);
    let selector = Selector::parse("h2, h3, dt, .intro, a[href]").unwrap();
    let has_heading = doc.select(&selector).any(|el| el.value().name() != "a" && ["全部章节", "正文", "章节列表", "全部章節"].iter().any(|s| plain(el).contains(s)));
    let mut body = !has_heading;
    let mut seen = HashSet::new();
    let mut chapters = Vec::new();
    for el in doc.select(&selector) {
        if el.value().name() != "a" {
            let title = plain(el);
            body = ["全部章节", "正文", "章节列表", "全部章節"].iter().any(|s| title.contains(s));
            continue;
        }
        if !body { continue; }
        if !has_heading && !el.ancestors().filter_map(ElementRef::wrap).any(|p| {
            p.attr("id") == Some("list") || p.value().classes().any(|c| matches!(c, "chapter-list" | "chapter" | "ml_list" | "cataloglist" | "listmain" | "profile-main"))
        }) { continue; }
        let Ok(url) = root.join(el.attr("href")?) else { continue; };
        let file = url.path().rsplit('/').next()?.strip_suffix(".html");
        let public_chapter = url.path().strip_prefix("/chapter/").and_then(|p| p.trim_end_matches('/').split_once('/'))
            .is_some_and(|(book, chapter)| !book.is_empty() && !chapter.is_empty() && book.bytes().chain(chapter.bytes()).all(|b| b.is_ascii_digit()));
        if !same_book(&root, &url) || !(public_chapter || PREFIXED_CHAPTER.is_match(url.path()) || file.is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))) { continue; }
        let title = plain(el);
        if title.is_empty() || !seen.insert(chapter_key(url.as_str())) { continue; }
        chapters.push(Chapter { title, url: url.into(), ..Default::default() });
        if chapters.len() > 20000 { return None; }
    }
    let next = doc.select(&Selector::parse("a[href]").unwrap()).find_map(|a| {
        if !matches!(plain(a).trim(), "下一页" | "下一頁") { return None; }
        let url = root.join(a.attr("href")?).ok()?;
        same_book(&root, &url).then(|| String::from(url))
    }).unwrap_or_default();
    (!chapters.is_empty()).then_some((chapters, next))
}

// Some desktop pages contain their catalog directly and have no separate link.
pub(super) fn has_catalog(base: &str, text: &str) -> bool {
    directory(base, text).is_some()
}

// Qimao's only static chapter anchor is often the latest chapter. The public
// detail payload separately identifies the start-reading destination.
fn qimao_reader(root: &reqwest::Url, text: &str) -> Option<reqwest::Url> {
    let pattern = regex::Regex::new(r#"(?:^|[,{;])\s*continue_read_url\s*:\s*("(?:\\.|[^"\\])*")"#).unwrap();
    let chapter_path = regex::Regex::new(r"^/shuku/\d+-\d+/$").unwrap();
    pattern.captures_iter(text).filter_map(|cap| {
        let raw: String = serde_json::from_str(&cap[1]).ok()?;
        let url = root.join(&raw).ok()?;
        (same_book(root, &url) && chapter_path.is_match(url.path())
            && url.query().is_none() && url.fragment().is_none()).then_some(url)
    }).next()
}

// Only infer missing pagination for an explicitly labelled numeric subpage of
// this chapter. A next chapter must never be appended to the current body.
pub(super) fn content_next(base: &str, text: &str) -> Option<String> {
    let root = reqwest::Url::parse(base).ok()?;
    let stem = |url: &reqwest::Url| -> Option<String> {
        static PREFIXED_PAGE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
            regex::Regex::new(r"^/(?:book|novel|wapbook)[_-](\d+)-(\d+)(?:_\d+)?/$").unwrap());
        if let Some(cap) = PREFIXED_PAGE.captures(url.path()) { return Some(format!("{}:{}", &cap[1], &cap[2])); }
        let file = url.path().rsplit('/').next()?.strip_suffix(".html")?;
        let (id, page) = file.split_once('_').unwrap_or((file, "1"));
        (!id.is_empty() && !page.is_empty() && id.bytes().chain(page.bytes()).all(|b| b.is_ascii_digit()))
            .then(|| id.to_owned())
    };
    let chapter = stem(&root)?;
    Html::parse_document(text).select(&Selector::parse("a[href]").unwrap()).find_map(|a| {
        if !matches!(plain(a).trim(), "下一页" | "下一頁") { return None; }
        let target = root.join(a.attr("href")?).ok()?;
        (same_book(&root, &target) && stem(&target).as_ref() == Some(&chapter)
            && target.path().trim_end_matches('/').rsplit('/').next()?.contains('_') && target != root
            && target.query().is_none() && target.fragment().is_none()).then(|| target.into())
    })
}

pub(super) fn toc(source: &Value, book: &Book, cancel: &AtomicBool, preview: &mut Option<Chapter>) -> Result<(Vec<Chapter>, bool), String> {
    let mut url = if book.toc_url.is_empty() { book.url.clone() } else { book.toc_url.clone() };
    let mut chapters = Vec::new();
    let mut seen = HashSet::new();
    let mut pages = HashSet::new();
    let mut entered_reader = false;
    for page in 1..=80 {
        if !pages.insert(chapter_key(&url)) { return Err(tr("正文分页出现循环").into()); }
        let (entries, next) = read_page_with_retry(source, &url, &url, "", page, Some(cancel), |text, _, _, final_url| {
            if let Some(result) = directory(final_url, &text) { return Ok(result); }
            let root = reqwest::Url::parse(final_url).map_err(|e| e.to_string())?;
            let doc = Html::parse_document(&text);
            #[cfg(windows)]
            if root.domain().is_some_and(|h| matches!(h, "qimao.com" | "www.qimao.com")) {
                let reader = if root.path().trim_end_matches('/').rsplit('/').next().is_some_and(|s| s.contains('-')) {
                    Some(root.clone())
                } else {
                    qimao_reader(&root, &text)
                };
                if let Some(reader) = reader {
                    *preview = Some(Chapter { title: tr("第一章试读").into(), url: reader.to_string(), ..Default::default() });
                    let chapters = super::dynamic_catalog::load(reader.as_str(), cancel)?;
                    return Ok((chapters, String::new()));
                }
            }
            let link = catalog_link(final_url, &text);
            if let Some(link) = link {
                if pages.contains(&chapter_key(&link)) { return Err(tr("未解析到章节目录").into()); }
                return Ok((Vec::new(), link));
            }
            if !entered_reader
                && let Some(entry) = super::start_reading(&doc, final_url)
                && let Ok(target) = root.join(&entry.url)
                && same_book(&root, &target)
                && !pages.contains(&chapter_key(&entry.url))
            {
                let link = entry.url.clone();
                *preview = Some(entry);
                entered_reader = true;
                return Ok((Vec::new(), link));
            }
            #[cfg(windows)]
            if super::dynamic_catalog::has_directory_tab(&doc) {
                return super::dynamic_catalog::load(final_url, cancel).map(|items| (items, String::new()));
            }
            return Err(tr("未解析到章节目录").into());
        })?;
        for entry in entries { if seen.insert(chapter_key(&entry.url)) { chapters.push(entry); } }
        if chapters.len() > 20000 { return Err(tr("章节目录过大").into()); }
        if next.is_empty() { return Ok((chapters, false)); }
        url = next;
    }
    Err(tr("目录分页超过本轮读取上限").into())
}

pub(super) fn body_fragment(text: &str) -> Option<String> {
    let doc = Html::parse_document(text);
    for selector in ["#htmlContent", "#nr_content", "#nr1", "#chaptercontent", ".chaptercontent", "#content", ".read-content", ".chapter-content", ".chapter-detail-article", ".novelcontent", "#view_content_txt"] {
        if let Some(el) = doc.select(&Selector::parse(selector).unwrap()).next() && !plain(el).trim().is_empty() {
            return Some(el.inner_html());
        }
    }
    None
}

pub(super) fn content(source: &Value, chapter: &Chapter, cancel: &AtomicBool) -> Result<String, String> {
    let mut url = chapter.url.clone();
    let mut visited = HashSet::new();
    let mut output = String::new();
    for page in 1..=20 {
        if !visited.insert(chapter_key(&url)) { return Err(tr("正文分页出现循环").into()); }
        let (body, next) = read_page_with_retry(source, &url, &url, "", page, Some(cancel), |text, _, _, final_url| {
            let doc = Html::parse_document(&text);
            let body = body_fragment(&text).ok_or_else(|| tr("未解析到正文，可能需要登录或规则已失效").to_owned())?;
            if body.chars().any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c)) { return Err(tr(public_pages::FONT).into()); }
            let root = reqwest::Url::parse(final_url).map_err(|e| e.to_string())?;
            let next = doc.select(&Selector::parse("a[href]").unwrap()).find_map(|a| {
                if !matches!(plain(a).trim(), "下一页" | "下一頁") { return None; }
                let url = root.join(a.attr("href")?).ok()?;
                same_book(&root, &url).then(|| String::from(url))
            }).unwrap_or_default();
            Ok((body, next))
        })?;
        output.push_str(&chapter_text(&body)?); output.push('\n');
        if output.len() > 2 * 1024 * 1024 { return Err(tr("章节正文过大").into()); }
        if next.is_empty() { return Ok(output); }
        url = next;
    }
    Err(tr("正文分页超过本轮读取上限").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn body_container_prefers_narrow_mobile_and_desktop_content() {
        let mobile = r#"<div id="content"><nav>上一章 目录 下一页</nav><div id="nr1"><p>正文段落</p></div><footer>推荐</footer></div>"#;
        let body = body_fragment(mobile).unwrap();
        assert!(body.contains("正文段落"));
        assert!(!body.contains("上一章") && !body.contains("推荐"));
        assert!(body_fragment("<nav>目录 下一页</nav>").is_none());
    }
    #[test]
    fn prefixed_detail_and_catalog_share_book_id_without_domain_rules() {
        let base = "http://wap.example.org/info-220096/";
        let html = r#"<a href="/wapbook-220096/">查看目录</a><a href="/wapbook-220096-75351320/">开始阅读</a>"#;
        assert_eq!(catalog_link(base, html).unwrap(), "http://wap.example.org/wapbook-220096/");
        assert!(catalog_link(base, &html.replace("wapbook-220096/", "wapbook-220097/")).is_none());
        let list = r#"<ul class="chapter"><li><a href="/wapbook-220096-75351320/">第一章</a></li><li><a href="/wapbook-220097-75351321/">其他书</a></li></ul>"#;
        let (rows, _) = directory("http://wap.example.org/wapbook-220096/", list).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].url.ends_with("220096-75351320/"));
        let with_next = format!("{list}<a href='/wapbook-220096_2/'>下一页</a>");
        assert!(directory("http://wap.example.org/wapbook-220096/", &with_next).unwrap().1.ends_with("220096_2/"));
        let chapter = "http://wap.example.org/wapbook-220096-75351320/";
        assert!(content_next(chapter, r#"<a href="/wapbook-220096-75351320_2/">下一页</a>"#).unwrap().ends_with("75351320_2/"));
        assert!(content_next(chapter, r#"<a href="/wapbook-220096-75351321_2/">下一页</a>"#).is_none());
    }
    #[test]
    fn inline_catalog_is_evidence_even_without_more_chapters_link() {
        let base = "http://www.example.org/130/130978/";
        let html = r#"<div id="list"><dl><dt>正文</dt><dd><a href="1.html">第一章</a></dd><dd><a href="2.html">第二章</a></dd></dl></div>"#;
        assert!(has_catalog(base, html));
        assert!(catalog_link(base, html).is_none());
        assert!(!has_catalog(base, r#"<div class="recommend"><a href="/other/1.html">推荐章节</a></div>"#));
        assert!(!has_catalog(base, &html.replace("1.html", "/other/1.html").replace("2.html", "/other/2.html")));
    }
    #[test]
    fn generic_catalog_relationships_preserve_explicit_api_rules() {
        for host in ["https://www.example.org", "https://m.example.co.uk"] {
            let root = format!("{host}/book/123");
            assert!(!valid_catalog_entry(&root, "/book/456"));
            assert!(!valid_catalog_entry(&root, "/chapter/456/789"));
            assert!(valid_catalog_entry(&root, "/chapter/123/789"));
            assert!(valid_catalog_entry(&root, "https://api.example.org/ajax/content/789"));
            assert!(valid_catalog_entry(&root, "/123/789.html"));
        }
        assert!(valid_catalog_entry("https://www.example.org/custom-entry", "/custom-chapter"));
        assert!(!valid_catalog_entry("https://www.example.org/book/123", "https://evil.example/chapter/123/789"));
    }
    #[test]
    fn generic_catalog_links_require_unambiguous_same_book_targets() {
        let root = "https://www.example.org/book/my_story/";
        assert_eq!(catalog_link(root, r#"<a href="list1.html">查看更多章节...</a>"#).unwrap(), "https://www.example.org/book/my_story/list1.html");
        assert!(catalog_link(root, r#"<a href="/book/other/list1.html">作品目录</a>"#).is_none());
        assert!(catalog_link(root, r#"<a href="list1.html">作品目录</a><a href="list2.html">目录</a>"#).is_none());
        assert!(catalog_link(root, r#"<a href="javascript:void(0)">作品目录</a>"#).is_none());
        assert!(catalog_link(root, r#"<a href="list1.html">最新章节</a>"#).is_none());
    }
    #[test]
    fn explicit_catalog_entry_avoids_recommendation_books() {
        let book = "https://www.xxsy.net/book/37567264603918507";
        let detail = r#"<a href="/chapterlist/37567264603918507">作品目录</a><div class="profile-main"><li><a href="/book/22088162209903804">推荐书</a></li></div>"#;
        assert_eq!(catalog_link(book, detail).unwrap(), "https://www.xxsy.net/chapterlist/37567264603918507");
        assert!(!valid_catalog_entry(book, "/book/22088162209903804"));
        assert!(!valid_catalog_entry(book, "/chapter/22088162209903804/1"));
        assert!(valid_catalog_entry(book, "/chapter/37567264603918507/100856820364540981"));
        let catalog = r#"<div class="profile-main"><li><a href="/chapter/37567264603918507/100856820364540981">第一章</a></li><li><a href="/book/22088162209903804">推荐书</a></li></div>"#;
        assert_eq!(directory("https://www.xxsy.net/chapterlist/37567264603918507", catalog).unwrap().0.len(), 1);
        assert_eq!(catalog_link("https://www.heiyan.com/book/139053", r#"<a href="/chapter/139053">目录</a><a href="/chapter/139053">开始阅读</a>"#).unwrap(), "https://www.heiyan.com/chapter/139053");
    }
    #[test]
    fn mobile_catalog_excludes_latest_and_keeps_pagination() {
        let html = r#"<div class="intro">最新章节预览</div><ul class="chapter"><li><a href="99.html">最新章</a></li></ul><div class="intro">正文</div><ul class="chapter"><li><a href="66388268.html">序章</a></li><li><a href="66388269.html">第一章</a></li></ul><a href="index_2.html">下一页</a>"#;
        let base = "http://m.example.org/147/147191/";
        let (rows, next) = directory(base, html).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[0].url.ends_with("/66388268.html"));
        assert!(next.ends_with("/index_2.html"));
        let doc = Html::parse_document(r#"<a href="/147/147191/66388268.html">开始阅读</a><a href="99.html">最新章节</a>"#);
        assert!(super::super::start_reading(&doc, base).unwrap().url.ends_with("/66388268.html"));
    }
    #[test]
    fn inferred_body_pagination_stays_in_current_chapter() {
        let base = "http://m.example.org/147/147191/66388268.html";
        assert!(content_next(base, r#"<a href="66388268_2.html">下一页</a>"#).unwrap().ends_with("66388268_2.html"));
        for html in [r#"<a href="66388269.html">下一章</a>"#, r#"<a href="66388269_2.html">下一页</a>"#, r#"<a href="https://evil.example/147/147191/66388268_2.html">下一页</a>"#] {
            assert!(content_next(base, html).is_none());
        }
    }
    #[test]
    fn qimao_start_uses_explicit_payload_instead_of_latest_anchor() {
        let root = reqwest::Url::parse("https://www.qimao.com/shuku/1879266/").unwrap();
        let html = r#"<a href="/shuku/1879266-1793959032/">最新章节</a><script>data={continue_read_url:"https:\u002F\u002Fwww.qimao.com\u002Fshuku\u002F1879266-17294904110001\u002F"};</script>"#;
        assert_eq!(qimao_reader(&root, html).unwrap().path(), "/shuku/1879266-17294904110001/");
        assert!(qimao_reader(&root, r#"<a href="/shuku/1879266-1793959032/">最新章节</a>"#).is_none());
        assert!(qimao_reader(&root, r#"{continue_read_url:"https://evil.example/shuku/1879266-1/"}"#).is_none());
        assert!(qimao_reader(&root, r#"{continue_read_url:"/shuku/999-1/"}"#).is_none());
    }
    #[test]
    fn static_catalog_excludes_latest_and_foreign_books() {
        let html = r#"<dl><dt>最新章节</dt><dd><a href="9.html">最新章</a></dd><dt>全部章节</dt><dd><a href="1.html">第一章</a></dd><dd><a href="/98/99999/2.html">别的书</a></dd><dd><a href="2.html">第二章</a></dd></dl><a href="index_2.html">下一页</a>"#;
        let (chapters, next) = directory("https://www.example.org/98/98104/", html).unwrap();
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].title, "第一章");
        assert_eq!(next, "https://www.example.org/98/98104/index_2.html");
        let root = reqwest::Url::parse("https://m.example.org/book/98104/").unwrap();
        assert!(same_book(&root, &reqwest::Url::parse("https://www.example.org/98/98104/").unwrap()));
        assert!(!same_book(&root, &reqwest::Url::parse("https://evil.example.org/98/98104/").unwrap()));
    }
    #[test]
    #[ignore = "explicit live diagnostic: needs UYV_READING_PROJECT and network"]
    fn live_yiqu_automatic_details_catalog_and_body() {
        let project = std::path::PathBuf::from(std::env::var_os("UYV_READING_PROJECT").expect("set project"));
        super::super::super::script::worker(super::super::super::library::root(&project), std::sync::Arc::new(AtomicBool::new(false)));
        let source = serde_json::json!({"bookSourceUrl":"https://www.yiqushuku.com/", "autoDiscover":true});
        let book = Book { title:"Diagnostic".into(), url:"https://m.yiqushuku.com/book/98104/".into(), source:field(&source, "bookSourceUrl").into(), ..Default::default() };
        let book = details(&source, &book).unwrap();
        eprintln!("detail_url={} catalog_url={}", book.url, book.toc_url);
        assert!(book.toc_url.ends_with("/98/98104/"));
        let cancel = AtomicBool::new(false);
        let (chapters, _) = toc(&source, &book, &cancel, &mut None).unwrap();
        eprintln!("public_chapter_links={}", chapters.len());
        assert!(!chapters.is_empty());
        let body = content(&source, &chapters[0], &cancel).unwrap();
        eprintln!("body_characters={}", body.chars().count());
        assert!(!body.trim().is_empty());
    }
}
