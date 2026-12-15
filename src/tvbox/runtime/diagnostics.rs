//! TVBox error records use an allowlist. Requests, provider messages and
//! arbitrary JS output can contain account data, signed URLs or search terms.
use super::*;
use std::{
    error::Error,
    fmt::{self, Write},
    sync::atomic::AtomicU64,
};

pub(in crate::tvbox) fn diagnostic(message: impl fmt::Display) {
    #[cfg(not(test))]
    let _ = crate::error_log::write("WARN", "tvbox/network", &message.to_string());
    #[cfg(test)]
    {
        let mut lines = TEST_LOG.lock().unwrap_or_else(|e| e.into_inner());
        if lines.len() == 512 {
            lines.pop_front();
        }
        lines.push_back(message.to_string());
    }
}

#[cfg(test)]
pub(super) static TEST_LOG: std::sync::Mutex<std::collections::VecDeque<String>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

#[derive(Clone, Copy)]
pub(in crate::tvbox) struct Trace {
    id: u64,
    channel: &'static str,
    operation: &'static str,
    site: u64,
    start: Instant,
    budget: Duration,
}

pub(super) fn operation(route: &str) -> &'static str {
    match route {
        "init" => "init",
        "home" => "home",
        "homeVideo" => "homeVideo",
        "search" => "search",
        "category" => "category",
        "detail" => "detail",
        "play" => "play",
        "config" => "config",
        "subscription" => "subscription",
        _ => "other",
    }
}

impl Trace {
    pub(in crate::tvbox) fn new(
        channel: &'static str,
        route: &str,
        key: &str,
        seconds: u64,
    ) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        // A per-process, keyed identifier correlates failures without storing
        // source names, paths or URLs, even for providers using a URL as key.
        use std::hash::BuildHasher;
        static HASH: std::sync::LazyLock<std::hash::RandomState> =
            std::sync::LazyLock::new(Default::default);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            channel,
            operation: operation(route),
            site: HASH.hash_one(key),
            start: Instant::now(),
            budget: Duration::from_secs(seconds),
        }
    }
    pub(super) fn deadline(self) -> Instant {
        self.start + self.budget
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "req={} channel={} op={} site={:016x} elapsed_ms={} budget_ms={}",
            self.id,
            self.channel,
            self.operation,
            self.site,
            self.start.elapsed().as_millis(),
            self.budget.as_millis()
        )
    }
}

// Do not print error.to_string() or Debug: even inner errors can quote URLs,
// proxy settings, header values or response bodies. Walk the entire typed
// chain, retaining OS codes and their system-provided descriptions.
pub(in crate::tvbox) fn cause(error: &(dyn Error + 'static)) -> String {
    let mut details = String::new();
    let mut next = Some(error);
    while let Some(err) = next {
        next = err.source();
        if let Some(http) = err.downcast_ref::<reqwest::Error>() {
            let _ = write!(
                details,
                " http={:?} timeout={} connect={} request={} redirect={} body={} decode={} builder={}",
                http.status().map(|code| code.as_u16()),
                http.is_timeout(),
                http.is_connect(),
                http.is_request(),
                http.is_redirect(),
                http.is_body(),
                http.is_decode(),
                http.is_builder()
            );
        } else if let Some(io) = err.downcast_ref::<std::io::Error>() {
            let _ = write!(details, " io={:?}", io.kind());
            if let Some(code) = io.raw_os_error() {
                let description = std::io::Error::from_raw_os_error(code)
                    .to_string()
                    .replace(['\r', '\n'], " ");
                let _ = write!(details, " os={code} reason={description:?}");
            }
            // io::Error::source may skip the wrapped error itself.
            if let Some(inner) = io.get_ref() {
                next = Some(inner);
            }
        } else if let Some(json) = err.downcast_ref::<serde_json::Error>() {
            let _ = write!(
                details,
                " json={:?} line={} column={}",
                json.classify(),
                json.line(),
                json.column()
            );
        }
    }
    if details.is_empty() {
        details.push_str(" cause=other");
    }
    details
}

// An adapter can write arbitrary lines on stdout. Never pass an untrusted
// field through just because it appeared in a bootstrap diagnostic record.
pub(super) fn node_event(value: &Value) -> Option<String> {
    let stage = value["stage"].as_str()?;
    let code = value["code"].as_str()?;
    if !matches!(
        stage,
        "resolve"
            | "check"
            | "download"
            | "cached"
            | "start"
            | "verify"
            | "commit"
            | "runtime"
            | "rejection"
    ) || !matches!(
        code,
        "TIMEOUT"
            | "DNS"
            | "REFUSED"
            | "RESET"
            | "UNREACHABLE"
            | "TLS"
            | "HTTP"
            | "MISSING"
            | "ACCESS"
            | "IN_USE"
            | "RESOURCE"
            | "CHECKSUM"
            | "CACHE_CHANGED"
            | "INVALID"
            | "OTHER"
    ) {
        return None;
    }
    let http = value["http"].as_u64().filter(|n| (100..=599).contains(n));
    Some(format!("stage={stage} code={code} http={http:?}"))
}

// A spider can return an upstream failure inside a successful local HTTP
// response. Only retain numeric status/error codes and known network errors.
pub(super) fn adapter_failure(value: &Value) -> Option<String> {
    for field in ["code", "statusCode", "status"] {
        let raw = &value[field];
        let number = raw.as_i64().or_else(|| raw.as_str()?.parse::<i64>().ok());
        if let Some(n) = number.filter(|n| (-9999..=-1).contains(n) || (400..=599).contains(n)) {
            return Some(format!("{field}={n}"));
        }
    }
    for field in ["code", "message", "msg", "error"] {
        if let Some(text) = value[field].as_str() {
            for tag in [
                "ECONNREFUSED",
                "ECONNRESET",
                "ETIMEDOUT",
                "ENOTFOUND",
                "EAI_AGAIN",
                "ENETUNREACH",
                "EHOSTUNREACH",
                "EPIPE",
                "EMFILE",
                "ENOBUFS",
                "EADDRINUSE",
                "EADDRNOTAVAIL",
                "UND_ERR_CONNECT_TIMEOUT",
                "UND_ERR_SOCKET",
                "ERR_TLS_CERT_ALTNAME_INVALID",
                "CERT_HAS_EXPIRED",
            ] {
                if text.contains(tag) {
                    return Some(format!("upstream={tag}"));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typed_errors_retain_os_evidence_without_copying_untrusted_text() {
        let inner = std::io::Error::from_raw_os_error(10061);
        let wrapped = std::io::Error::other(inner);
        assert!(cause(&wrapped).contains("os=10061"));
        let raw = std::io::Error::other("Cookie: PRIVATE https://user:pass@example.invalid/");
        assert!(!cause(&raw).contains("PRIVATE"));
        let a = Trace::new("js", "search", "PRIVATE", 12);
        let b = Trace::new("js", "PRIVATE", "PRIVATE", 12);
        assert_eq!(a.site, b.site);
        assert_ne!(a.id, b.id);
        let text = format!("{a} {b}");
        assert!(!text.contains("PRIVATE"));
        assert!(text.contains("op=search") && text.contains("budget_ms=12000"));
    }

    #[test]
    fn only_allowlisted_adapter_fields_reach_the_log() {
        assert_eq!(
            node_event(&json!({"stage":"runtime","code":"DNS","msg":"PRIVATE"})).as_deref(),
            Some("stage=runtime code=DNS http=None")
        );
        assert!(node_event(&json!({"stage":"runtime","code":"DNS\nPRIVATE"})).is_none());
        assert!(node_event(&json!({"stage":"PRIVATE","code":"DNS"})).is_none());
        assert_eq!(
            adapter_failure(&json!({"code":"503","message":"PRIVATE"})).as_deref(),
            Some("code=503")
        );
        assert_eq!(
            adapter_failure(&json!({"error":"ECONNRESET https://PRIVATE"})).as_deref(),
            Some("upstream=ECONNRESET")
        );
        assert!(adapter_failure(&json!({"code":200,"message":"PRIVATE","list":[]})).is_none());
    }
}
