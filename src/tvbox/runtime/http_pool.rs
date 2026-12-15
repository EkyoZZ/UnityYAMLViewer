//! Resettable HTTP clients for direct CMS requests and poster downloads.
use reqwest::blocking::{Client, RequestBuilder, Response};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

pub(in crate::tvbox) static CMS: Pool = Pool::new(|| {
    Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .user_agent("UnityYAMLViewer/CMS")
        .build()
});
pub(super) static POSTERS: Pool = Pool::new(|| {
    Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(12))
        .pool_max_idle_per_host(8)
        .user_agent("UnityYAMLViewer/utvbox")
        .build()
});

pub(in crate::tvbox) fn reset() {
    CMS.reset();
    POSTERS.reset();
}

struct Session {
    client: Arc<Client>,
    failures: u8,
}

pub(in crate::tvbox) struct Pool {
    build: fn() -> reqwest::Result<Client>,
    current: Mutex<Option<Session>>,
}

impl Pool {
    const fn new(build: fn() -> reqwest::Result<Client>) -> Self {
        Self {
            build,
            current: Mutex::new(None),
        }
    }

    fn reset(&self) {
        let previous = self
            .current
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        drop(previous);
    }

    fn client(&self) -> reqwest::Result<Arc<Client>> {
        let mut current = self.current.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(session) = current.as_ref() {
            return Ok(session.client.clone());
        }
        // Only cache successful construction. A temporary resource failure must
        // not prevent the next request from trying again.
        let client = Arc::new((self.build)()?);
        *current = Some(Session {
            client: client.clone(),
            failures: 0,
        });
        Ok(client)
    }

    fn report(&self, client: &Arc<Client>, failed: bool) {
        let mut current = self.current.lock().unwrap_or_else(|e| e.into_inner());
        let Some(session) = current.as_mut() else {
            return;
        };
        // A request from before a refresh can complete after its replacement.
        if !Arc::ptr_eq(client, &session.client) {
            return;
        }
        if failed {
            session.failures += 1;
            if session.failures >= 2 {
                *current = None;
            }
        } else {
            session.failures = 0;
        }
    }

    pub(in crate::tvbox) fn send(
        &self,
        request: impl FnOnce(&Client) -> RequestBuilder,
    ) -> reqwest::Result<Response> {
        let client = self.client()?;
        // No pool lock during I/O. Never replay the request or extend its timeout.
        let result = request(&client).send();
        match &result {
            Ok(_) => self.report(&client, false),
            Err(e) if e.is_connect() || e.is_timeout() || e.is_request() => {
                self.report(&client, true);
            }
            Err(_) => {}
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_construction_is_not_cached() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static FIRST: AtomicBool = AtomicBool::new(true);
        let pool = Pool::new(|| {
            if FIRST.swap(false, Ordering::Relaxed) {
                Client::builder().user_agent("invalid\nagent").build()
            } else {
                Client::builder().no_proxy().build()
            }
        });
        assert!(pool.client().is_err());
        let first = pool.client().unwrap();
        assert!(Arc::ptr_eq(&first, &pool.client().unwrap()));
    }

    #[test]
    fn consecutive_failures_and_manual_refresh_replace_only_the_current_client() {
        let pool = Pool::new(|| Client::builder().no_proxy().build());
        let first = pool.client().unwrap();
        pool.report(&first, true);
        pool.report(&first, false);
        pool.report(&first, true);
        assert!(Arc::ptr_eq(&first, &pool.client().unwrap()));
        pool.report(&first, true);
        let next = pool.client().unwrap();
        assert!(!Arc::ptr_eq(&first, &next));
        pool.reset();
        let fresh = pool.client().unwrap();
        assert!(!Arc::ptr_eq(&next, &fresh));
        pool.report(&fresh, true);
        pool.report(&next, true);
        pool.report(&next, true);
        assert!(Arc::ptr_eq(&fresh, &pool.client().unwrap()));
    }
}
