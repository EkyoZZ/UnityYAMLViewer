//! Fallback for a public desktop page with a tab populated by JavaScript.
use super::*;
use crate::webview_host::{get_string, open, pump};
use std::{sync::mpsc, time::Instant};
use webview2_com::{ExecuteScriptCompletedHandler, NavigationStartingEventHandler};
use webview2_windows::core::HSTRING;

pub(super) fn has_directory_tab(doc: &Html) -> bool {
    doc.select(&Selector::parse("[role=tabpanel], [role=tab]").unwrap())
        .any(|el| {
            ["id", "aria-labelledby", "aria-controls"]
                .iter()
                .any(|key| {
                    el.attr(key).is_some_and(|s| {
                        let key = s.to_ascii_lowercase();
                        ["catalog", "chapter", "directory", "toc", "mulu"]
                            .iter()
                            .any(|name| key.contains(name))
                    })
                })
                || (el.attr("role") == Some("tab") && plain(el).starts_with("目录"))
        })
}

#[derive(Deserialize)]
struct Catalog {
    count: usize,
    rows: Vec<Row>,
}
#[derive(Deserialize)]
struct Row {
    title: String,
    url: String,
    locked: bool,
}

fn validate(page: &reqwest::Url, catalog: Catalog) -> Result<Vec<Chapter>, String> {
    let invalid = || tr("未解析到章节目录").to_owned();
    if !(1..=20000).contains(&catalog.count) || catalog.rows.len() != catalog.count {
        return Err(invalid());
    }
    let domain = page.domain().ok_or_else(invalid)?;
    let domain = domain.strip_prefix("www.").unwrap_or(domain);
    let suffix = format!(".{domain}");
    let mut seen = HashSet::new();
    let mut entries = Vec::with_capacity(catalog.count);
    for row in catalog.rows {
        let url = reqwest::Url::parse(&row.url).map_err(|_| invalid())?;
        let host = url.domain().ok_or_else(invalid)?;
        if !(host == domain || host.ends_with(&suffix))
            || url.scheme() != page.scheme()
            || url.port() != page.port()
            || !url.username().is_empty()
            || url.password().is_some()
            || row.title.trim().is_empty()
            || url.as_str().contains(",{")
            || url.fragment().is_some()
            || !seen.insert(chapter_key(url.as_str()))
        {
            return Err(invalid());
        }
        entries.push(Chapter {
            title: row.title,
            url: url.into(),
            locked: row.locked,
            ..Default::default()
        });
    }
    Ok(entries)
}

pub(super) fn load(raw: &str, cancel: &AtomicBool) -> Result<Vec<Chapter>, String> {
    let missing = || tr("未解析到章节目录").to_owned();
    let page = reqwest::Url::parse(raw).map_err(|_| missing())?;
    if page.scheme() != "https"
        || !page.domain().is_some_and(|s| s.contains('.'))
        || !page.username().is_empty()
        || page.password().is_some()
    {
        return Err(missing());
    }
    let end = Instant::now() + Duration::from_secs(14);
    let timeout = tr("未解析到章节目录");
    let host = open("webview2-reading", cancel, end, timeout)?;
    let web = &host.web;
    let origin = page.origin();
    let setup = unsafe {
        (|| -> webview2_windows::core::Result<()> {
            let settings = web.Settings()?;
            settings.SetAreDefaultScriptDialogsEnabled(false)?;
            settings.SetAreHostObjectsAllowed(false)?;
            settings.SetIsWebMessageEnabled(false)?;
            let mut token = 0;
            web.add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let target = get_string(|out| args.Uri(out))?;
                        if !reqwest::Url::parse(&target).is_ok_and(|u| u.origin() == origin) {
                            args.SetCancel(true)?;
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            web.Navigate(&HSTRING::from(raw))
        })()
    };
    setup.map_err(|err| format!("{} ({})", tr("无法初始化 WebView2"), err.code()))?;
    let script = HSTRING::from(if page.domain().is_some_and(|h| matches!(h, "qimao.com" | "www.qimao.com")) {
        include_str!("qimao_catalog.js")
    } else { include_str!("catalog_tab.js") });
    while Instant::now() < end {
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("任务已取消").into());
        }
        let (tx, rx) = mpsc::channel();
        let handler = ExecuteScriptCompletedHandler::create(Box::new(move |status, text| {
            let _ = tx.send(status.ok().map(|_| text));
            Ok(())
        }));
        unsafe { web.ExecuteScript(&script, &handler) }.map_err(|_| missing())?;
        if let Some(json) = pump(&rx, cancel, end, timeout)?
            && let Ok(data) = serde_json::from_str::<Catalog>(&json)
        {
            return validate(&page, data);
        }
        std::thread::sleep(Duration::from_millis(180));
    }
    Err(missing())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dynamic_directory_requires_all_links_and_preserves_reading_host() {
        let doc =
            Html::parse_document("<div role='tabpanel' aria-labelledby='tab-catalogue'></div>");
        assert!(has_directory_tab(&doc));
        let base = reqwest::Url::parse("https://www.example.org/detail/7").unwrap();
        let row = |url: &str, locked| Row {
            title: "章节".into(),
            url: url.into(),
            locked,
        };
        let first = "https://read.example.org/chapter/7/10.html";
        let second = "https://read.example.org/chapter/7/11.html";
        let data = |url| Catalog {
            count: 2,
            rows: vec![row(first, false), row(url, true)],
        };
        let entries = validate(&base, data(second)).unwrap();
        assert_eq!(entries[0].url, first);
        assert!(!entries[0].locked && entries[1].locked);
        assert!(validate(&base, data(first)).is_err());
        assert!(validate(&base, data("https://badexample.org/1")).is_err());
        assert!(
            validate(
                &base,
                Catalog {
                    count: 2,
                    rows: vec![row(first, false)]
                }
            )
            .is_err()
        );
    }
}
