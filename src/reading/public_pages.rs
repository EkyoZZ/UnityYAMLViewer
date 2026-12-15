//! Public book pages only. Never forward source credentials to a fallback site.
use super::engine::{self, Book, Chapter};
use crate::localization::tr;
use scraper::{Html, Selector};
use serde_json::Value;
use std::collections::HashSet;

pub(super) const LOCKED: &str = "章节需要登录或订阅，无法获取完整正文";
pub(super) const FONT: &str = "本章使用网页专用字体，请在官网阅读";
pub(super) const SAMPLE: &str = "缓存可能只有试读片段，请在官网核对";
pub(super) fn terminal(message: &str) -> bool {
    message == tr(LOCKED) || message == tr(FONT) || message == tr(SAMPLE)
}

fn page_id<'a>(url: &'a str, prefix: &str) -> Option<&'a str> {
    let id = url
        .strip_prefix(prefix)?
        .split(['?', '#'])
        .next()?
        .trim_end_matches('/');
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}
pub(super) fn fan_book(url: &str) -> bool {
    page_id(url, "https://fanqienovel.com/page/").is_some()
}
pub(super) fn fan_chapter(url: &str) -> bool {
    page_id(url, "https://fanqienovel.com/reader/").is_some()
}
pub(super) fn use_public(source: &Value, url: &str) -> bool {
    fan_book(url)
        && engine::field(source, "jsLib").contains("Packages.")
        && (engine::field(&source["ruleBookInfo"], "init").contains("FQ_detailInit")
            || engine::field(&source["ruleToc"], "chapterList").contains("FQ_api"))
}
pub(super) fn qq_chapter(url: &str) -> bool {
    let Some(path) = url.strip_prefix("https://book.qq.com/book-read/") else {
        return false;
    };
    let Some((book, chapter)) = path.split_once('/') else {
        return false;
    };
    !book.is_empty() && book.bytes().all(|b| b.is_ascii_digit()) && page_id(chapter, "").is_some()
}
pub(super) fn suspected(chapter: &Chapter, text: &str) -> bool {
    let text = text.trim_end();
    qq_chapter(&chapter.url)
        && text.chars().take(301).count() <= 300
        && (text.ends_with("...") || text.ends_with('…'))
}
pub(super) fn purchase(url: &str, html: &str) -> bool {
    qq_chapter(url)
        && html.contains("purchase")
        && Html::parse_document(html)
            .select(&Selector::parse(".purchase").unwrap())
            .any(|el| {
                el.text()
                    .any(|s| s.contains("订阅本章") || s.contains("购买本章"))
            })
}
pub(super) fn qq_locks(url: &str, text: &str) -> HashSet<String> {
    if !url.starts_with("https://book.qq.com/book-chapter/") {
        return HashSet::new();
    }
    let html = Html::parse_document(text);
    let lock = Selector::parse(".lock").unwrap();
    let link = Selector::parse("a[href]").unwrap();
    html.select(&Selector::parse("li.list").unwrap())
        .filter_map(|row| {
            row.select(&lock).next()?;
            let href = row.select(&link).next()?.value().attr("href")?;
            engine::absolute(url, href).ok().filter(|u| qq_chapter(u))
        })
        .collect()
}
fn fetch(url: &str) -> Result<Html, String> {
    if !fan_book(url) && !fan_chapter(url) {
        return Err(tr("未解析到章节目录").into());
    }
    let url = url.split(['?', '#']).next().unwrap().trim_end_matches('/');
    let (text, base) = engine::fetch(&Value::Null, url, url, "", 1)?;
    if base.split(['?', '#']).next().unwrap().trim_end_matches('/') != url {
        return Err(tr("未解析到正文，可能需要登录或规则已失效").into());
    }
    Ok(Html::parse_document(&text))
}
pub(super) fn details(mut book: Book) -> Result<Book, String> {
    let html = fetch(&book.url)?;
    for (selector, target) in [
        (".info-name h1", &mut book.title),
        (".author-name-text", &mut book.author),
        (".page-abstract-content", &mut book.intro),
        (".info-last-title", &mut book.latest),
    ] {
        if let Some(el) = html.select(&Selector::parse(selector).unwrap()).next() {
            let value = engine::plain(el);
            if !value.is_empty() {
                *target = value
            }
        }
    }
    book.toc_url = book.url.clone();
    Ok(book)
}
pub(super) fn toc(book: &Book) -> Result<Vec<Chapter>, String> {
    catalog(&fetch(&book.url)?, &book.url)
}
fn catalog(html: &Html, base: &str) -> Result<Vec<Chapter>, String> {
    let mut seen = HashSet::new();
    let mut chapters = Vec::new();
    let link = Selector::parse("a.chapter-item-title[href]").unwrap();
    let lock = Selector::parse(".chapter-item-lock").unwrap();
    for row in html.select(&Selector::parse(".chapter-item").unwrap()) {
        let Some(a) = row.select(&link).next() else {
            continue;
        };
        let title = engine::plain(a);
        let url = engine::absolute(base, a.value().attr("href").unwrap_or_default())?;
        if !fan_chapter(&url) || title.is_empty() {
            continue;
        }
        let url = url.split(['?', '#']).next().unwrap().to_owned();
        if seen.insert(url.clone()) {
            chapters.push(Chapter {
                title,
                url,
                locked: row.select(&lock).next().is_some(),
                ..Default::default()
            });
        }
        if chapters.len() > 20000 {
            return Err(tr("章节目录过大").into());
        }
    }
    let count = regex::Regex::new(r"目录\s*([0-9]+)\s*章").unwrap();
    let expected = html.select(&Selector::parse("h3").unwrap()).find_map(|h| {
        let text = h.text().collect::<String>();
        count.captures(&text)?[1].parse::<usize>().ok()
    });
    if chapters.is_empty() || expected != Some(chapters.len()) {
        return Err(format!(
            "{} ({}/{})",
            tr("未解析到章节目录"),
            chapters.len(),
            expected.unwrap_or_default()
        ));
    }
    Ok(chapters)
}
pub(super) fn content(url: &str) -> Result<String, String> {
    readable(&fetch(url)?)
}
fn readable(html: &Html) -> Result<String, String> {
    let selector = Selector::parse(".muye-reader-content").unwrap();
    let node = html
        .select(&selector)
        .next()
        .ok_or_else(|| tr("未解析到正文，可能需要登录或规则已失效").to_owned())?;
    let text = engine::plain(node);
    if text
        .chars()
        .any(|c| matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{fffd}'))
    {
        return Err(tr(FONT).into());
    }
    if text.contains("解锁本章") || text.contains("剩余内容请") {
        return Err(tr(LOCKED).into());
    }
    if text.len() > 2 * 1024 * 1024 {
        return Err(tr("章节正文过大").into());
    }
    engine::chapter_text(&text)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_directory_checks_count_origin_and_locks() {
        let page = r#"<h3>目录<!-- -->2章</h3>
        <div class="chapter-item"><a class="chapter-item-title" href="/reader/1">甲</a></div>
        <div class="chapter-item"><a class="chapter-item-title" href="/reader/2">乙</a><i class="chapter-item-lock"></i></div>"#;
        let url = "https://fanqienovel.com/page/123";
        let chapters = catalog(&Html::parse_document(page), url).unwrap();
        assert!(!chapters[0].locked && chapters[1].locked);
        assert!(catalog(&Html::parse_document(&page.replace("2章", "3章")), url).is_err());
        assert!(!fan_book("https://fanqienovel.com.fake/page/123"));
        assert!(!fan_chapter("https://fanqienovel.com/reader/1/other"));
    }
    #[test]
    fn reject_font_codes_and_recognize_subscription() {
        let html = |s: &str| {
            Html::parse_document(&format!(
                "<div class='muye-reader-content'><p>{s}</p><p>乙</p></div>"
            ))
        };
        assert_eq!(readable(&html("甲")).unwrap(), "甲\n乙");
        assert!(readable(&html("\u{e401}")).is_err());
        let url = "https://book.qq.com/book-read/123/21";
        assert!(purchase(url, "<div class='purchase'>登录订阅本章</div>"));
        assert!(!purchase(url, "<p>登录订阅本章</p>"));
        let chapter = Chapter {
            url: url.into(),
            ..Default::default()
        };
        assert!(suspected(&chapter, "短试读...\n"));
        assert!(!suspected(&chapter, "短章。"));
        assert!(!suspected(&chapter, &format!("{}...", "文".repeat(301))));
        assert!(!suspected(&Chapter::default(), "短试读..."));
        assert!(
            qq_locks(
                "https://book.qq.com/book-chapter/123",
                "<li class='list'><a href='/book-read/123/21'>甲</a><i class='lock'></i></li>"
            )
            .contains(url)
        );
    }
}
