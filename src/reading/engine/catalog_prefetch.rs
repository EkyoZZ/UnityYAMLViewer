//! Bounded download-ahead for an already enumerated public catalog.
//! Parsing and source scripts still execute on the catalog caller's thread.
use super::*;

#[cfg(test)]
thread_local! { pub(super) static DISABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

pub(super) struct CatalogBatch {
    urls: Vec<String>,
    race: PageRace,
    ready: std::collections::HashMap<usize, Result<PageData, String>>,
    consumed: HashSet<usize>,
}

impl CatalogBatch {
    pub(super) fn new(source: &Value, urls: &[String], page: usize) -> Option<Self> {
        #[cfg(test)]
        if DISABLED.with(|value| value.get()) { return None; }
        if urls.len() < 2 || urls.len() > 3 || super::super::script::source_route(source) != 0
            || !discovery::public_headers(&source["header"]) { return None; }
        let first = reqwest::Url::parse(&urls[0]).ok()?;
        let mut requests = Vec::new();
        let mut client = None;
        for (index, raw) in urls.iter().enumerate() {
            let url = reqwest::Url::parse(raw).ok()?;
            if url.origin() != first.origin() || !matches!(url.scheme(), "http" | "https")
                || url.query().is_some() || url.fragment().is_some()
                || !url.username().is_empty() || url.password().is_some() { return None; }
            let (candidate_client, request) = page_request(source, raw, raw, "", page + index, 8 * 1024 * 1024).ok()?.build_split();
            let request = request.ok()?;
            // Multiple-host races and private/special requests keep their
            // existing path; download-ahead never replaces their route choice.
            if request.method() != reqwest::Method::GET || request.body().is_some()
                || page_hosts(source, &request).is_some()
                || request.headers().keys().any(|h| !public_header_name(h.as_str()) && !route_context_header(h.as_str())) { return None; }
            client.get_or_insert(candidate_client);
            requests.push((index, request));
        }
        Some(Self { urls:urls.to_vec(), race:PageRace::new(client?, requests, true), ready:Default::default(), consumed:Default::default() })
    }

    pub(super) fn contains(&self, url: &str) -> bool {
        self.urls.iter().position(|candidate| candidate == url).is_some_and(|i| !self.consumed.contains(&i))
    }

    pub(super) fn take(&mut self, url: &str, cancel: &AtomicBool) -> Result<Option<Result<PageData, String>>, String> {
        let Some(index) = self.urls.iter().position(|candidate| candidate == url) else { return Ok(None); };
        if self.consumed.contains(&index) { return Ok(None); }
        loop {
            if cancel.load(Ordering::Relaxed) { return Err(tr("任务已取消").into()); }
            if let Some(result) = self.ready.remove(&index) {
                self.consumed.insert(index);
                return Ok(Some(result));
            }
            let Some((finished, result)) = self.race.next(Some(cancel))? else {
                return Err(tr("网页请求线程异常退出，请重试").into());
            };
            self.ready.insert(finished, result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{Read, Write}, net::TcpListener};

    #[test]
    fn batch_downloads_together_but_delivers_in_catalog_order() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let end = std::time::Instant::now() + Duration::from_secs(5);
            let mut sockets = Vec::new();
            while sockets.len() < 3 && std::time::Instant::now() < end {
                let Ok((mut socket, _)) = listener.accept() else { std::thread::sleep(Duration::from_millis(5)); continue; };
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut request = [0; 2048];
                let n = socket.read(&mut request).unwrap();
                let path = String::from_utf8_lossy(&request[..n]).lines().next().unwrap().split_whitespace().nth(1).unwrap().to_owned();
                sockets.push((path, socket));
            }
            assert_eq!(sockets.len(), 3, "all requests must arrive before any response");
            sockets.sort_by(|a, b| b.0.cmp(&a.0));
            for (path, mut socket) in sockets { write!(socket, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{path}", path.len()).unwrap(); }
        });
        let urls = (1..=3).map(|n| format!("{origin}/page{n}")).collect::<Vec<_>>();
        let source = serde_json::json!({"bookSourceUrl":origin});
        let mut batch = CatalogBatch::new(&source, &urls, 2).unwrap();
        let stop = batch.race.stop.clone();
        let cancel = AtomicBool::new(false);
        cancel.store(true, Ordering::Relaxed);
        assert!(batch.take(&urls[0], &cancel).is_err());
        cancel.store(false, Ordering::Relaxed);
        for (i, url) in urls.iter().enumerate() {
            let data = batch.take(url, &cancel).unwrap().unwrap().unwrap();
            assert_eq!(data.0, format!("/page{}", i + 1).as_bytes());
            assert!(!batch.contains(url));
        }
        drop(batch);
        assert!(stop.load(Ordering::Relaxed));
        server.join().unwrap();
    }

    #[test]
    fn batch_keeps_special_and_multi_route_requests_on_existing_path() {
        let source = serde_json::json!({"bookSourceUrl":"http://127.0.0.1:1/"});
        let urls = vec!["http://127.0.0.1:1/1".into(), "http://127.0.0.1:1/2".into()];
        for header in [serde_json::json!({"Cookie":"private"}), serde_json::json!({"Authorization":"private"}), serde_json::json!({"X-Signature":"private"})] {
            let mut private = source.clone(); private["header"] = header;
            assert!(CatalogBatch::new(&private, &urls, 1).is_none());
        }
        assert!(CatalogBatch::new(&source, &[urls[0].clone(), "http://127.0.0.1:2/2".into()], 1).is_none());
        assert!(CatalogBatch::new(&source, &[urls[0].clone(), "http://127.0.0.1:1/2?token=private".into()], 1).is_none());
        assert!(CatalogBatch::new(&source, &urls[..1], 1).is_none());
        let source = serde_json::json!({"bookSourceUrl":"https://m.example.org/"});
        assert!(CatalogBatch::new(&source, &["https://m.example.org/1".into(), "https://m.example.org/2".into()], 1).is_none());
    }
}
