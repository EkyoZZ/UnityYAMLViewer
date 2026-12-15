//! Recovery is shared by all sites and players using one CatPaw subscription.
//! No request holds the session lock across HTTP, startup or child cleanup.
use super::*;
use crate::tvbox::{Site, stations};
use std::{
    collections::HashMap,
    sync::{Arc, Condvar, Mutex, MutexGuard},
};

const CACHED_START: Duration = Duration::from_secs(15);
const ONLINE_START: Duration = Duration::from_secs(45);
const RESTART_INTERVAL: Duration = Duration::from_secs(30);

pub(in crate::tvbox) struct Service {
    node: PathBuf,
    root: PathBuf,
    state: Mutex<State>,
    changed: Condvar,
    pub resolved: String,
    pub offline: bool,
    pub from_cache: bool,
}

struct State {
    session: Session,
    epoch: u64,
    checking: bool,
    last_probe: Option<Instant>,
    last_restart: Option<Instant>,
    // false while a caller initializes the replacement on behalf of this site.
    initialized: HashMap<String, bool>,
    previous_bases: Arc<Vec<String>>,
}

impl State {
    fn remember(&mut self, base: String) {
        let bases = Arc::make_mut(&mut self.previous_bases);
        bases.retain(|old| *old != base);
        bases.insert(0, base);
        bases.truncate(8);
    }
}

impl Service {
    pub(in crate::tvbox) fn start(
        source: &str,
        project: &Path,
        identity: &str,
        node: &Path,
        cache_first: bool,
        cancel: &AtomicBool,
        progress: &dyn Fn(&str),
    ) -> Result<Self, String> {
        let root = Self::cache_root(source, project, identity)?;
        Self::start_in(source, root, node, cache_first, cancel, progress)
    }

    pub(in crate::tvbox) fn cache_root(source: &str, project: &Path, identity: &str) -> Result<PathBuf, String> {
        let canonical = fs::canonicalize(project).map_err(|e| e.to_string())?;
        let partition = if identity.is_empty() {
            source.to_owned()
        } else {
            format!("{source}\n{identity}")
        };
        let key = format!(
            "{:x}",
            Sha256::digest(format!("{}\n{partition}", canonical.display()).as_bytes())
        );
        Ok(crate::third_party::component_root()?
            .join("utvbox-sources")
            .join(key))
    }

    fn start_in(
        source: &str,
        root: PathBuf,
        node: &Path,
        cache_first: bool,
        cancel: &AtomicBool,
        progress: &dyn Fn(&str),
    ) -> Result<Self, String> {
        let launch = |cached: bool| {
            let budget = if cached { CACHED_START } else { ONLINE_START };
            Session::launch(
                source,
                &root,
                node,
                cached.then_some(""),
                Instant::now() + budget,
                cancel,
                progress,
            )
        };
        let mut cache_hit = cache_first;
        let session = launch(cache_first)
            .or_else(|error| {
                if cancel.load(Ordering::Relaxed) {
                    return Err(error);
                }
                cache_hit = false;
                diagnostic(format!("startup failed cache={cache_first} fallback=true"));
                launch(!cache_first)
            })
            .inspect_err(|_| {
                if !cancel.load(Ordering::Relaxed) {
                    diagnostic("startup failed fallback=false");
                }
            })?;
        if cache_first || session.offline {
            diagnostic(format!(
                "stage=startup ready=true cache_first={cache_first} from_cache={} node={} local={} elapsed_ms={}",
                session.offline,
                session.child.id(),
                local_endpoint(&session.base),
                session.started.elapsed().as_millis()
            ));
        }
        Ok(Self {
            node: node.into(),
            root,
            resolved: session.resolved.clone(),
            offline: session.offline && !cache_hit,
            from_cache: session.offline,
            state: Mutex::new(State {
                session,
                epoch: 0,
                checking: false,
                last_probe: None,
                last_restart: None,
                initialized: HashMap::new(),
                previous_bases: Arc::default(),
            }),
            changed: Condvar::new(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(in crate::tvbox) fn base(&self) -> String {
        self.lock().session.base.clone()
    }

    // Only called for the same project, subscription ID and source address.
    // Episode IDs and parser links can contain the former local proxy URL.
    pub(in crate::tvbox) fn remember_previous(&self, previous: &Self) {
        let (origins, base) = {
            let old = previous.lock();
            (old.previous_bases.clone(), old.session.base.clone())
        };
        let mut state = self.lock();
        state.previous_bases = origins;
        state.remember(base);
    }

    pub(in crate::tvbox) fn updated_urls(&self, value: &Value) -> Option<Value> {
        let (origins, base) = {
            let state = self.lock();
            if state.previous_bases.is_empty() {
                return None;
            }
            (state.previous_bases.clone(), state.session.base.clone())
        };
        Some(stations::rebase_from(value, &origins, &base))
    }

    // A slow spider or an HTTP error is not evidence of a dead adapter. Probe
    // the same loopback service independently, never through the system proxy.
    fn responsive(base: &str, trace: Trace) -> bool {
        let local = local_endpoint(base);
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_millis(900))
            .build();
        let client = match client {
            Ok(client) => client,
            Err(e) => {
                diagnostic(format!(
                    "{trace} local={local} probe=client_failed{}",
                    cause(&e)
                ));
                return true;
            }
        };
        (1..=2).any(|attempt| {
            let start = Instant::now();
            let result = client.get(format!("{base}/config")).send();
            let detail = match &result {
                Ok(response) => format!(" http={}", response.status().as_u16()),
                Err(error) => cause(error),
            };
            diagnostic(format!(
                "{trace} local={local} probe={attempt} probe_ms={}{}",
                start.elapsed().as_millis(),
                detail
            ));
            result.is_ok()
        })
    }

    fn check_and_replace(&self, exited: bool, trace: Trace) {
        let (base, generation, pid) = {
            let state = self.lock();
            let session = &state.session;
            (
                session.base.clone(),
                session.generation.clone(),
                session.child.id(),
            )
        };
        let local = local_endpoint(&base);
        let responsive = !exited && Self::responsive(&base, trace);
        let replacement = if responsive {
            diagnostic(format!("{trace} node={pid} local={local} restart=skipped"));
            None
        } else {
            self.lock().last_restart = Some(Instant::now());
            diagnostic(format!(
                "{trace} node={pid} local={local} restart=starting exited={exited}"
            ));
            // Never fetch or execute a newer subscription on an automatic retry.
            // The bootstrap validates both file hashes and the pinned generation.
            if generation.is_empty() {
                None
            } else {
                Session::launch(
                    "",
                    &self.root,
                    &self.node,
                    Some(&generation),
                    Instant::now() + CACHED_START,
                    &AtomicBool::new(false),
                    &|_| {},
                )
                .ok()
            }
        };
        if let Some(session) = &replacement {
            diagnostic(format!(
                "{trace} node={pid} local={local} restart=recovered new_node={} new_local={}",
                session.child.id(),
                local_endpoint(&session.base)
            ));
        } else if !responsive {
            diagnostic(format!("{trace} node={pid} local={local} restart=failed"));
        }
        let mut state = self.lock();
        let previous = if let Some(session) = replacement {
            state.epoch += 1;
            state.initialized.clear();
            let old = std::mem::replace(&mut state.session, session);
            state.remember(old.base.clone());
            Some(old)
        } else {
            None
        };
        state.checking = false;
        self.changed.notify_all();
        drop(state);
        drop(previous);
    }

    fn recover(self: &Arc<Self>, epoch: u64, trace: Trace) -> bool {
        let deadline = trace.deadline();
        let mut state = self.lock();
        if state.epoch != epoch {
            return true;
        }
        if !state.checking {
            let status = state.session.child.try_wait().ok().flatten();
            let exited = status.is_some();
            if state
                .last_restart
                .is_some_and(|at| at.elapsed() < RESTART_INTERVAL)
                || (!exited
                    && state
                        .last_probe
                        .is_some_and(|at| at.elapsed() < Duration::from_secs(5)))
            {
                drop(state);
                diagnostic(format!("{trace} recovery=rate_limited"));
                return false;
            }
            state.last_probe = Some(Instant::now());
            state.checking = true;
            let service = self.clone();
            // A timed-out caller leaves immediately. The next operation can use
            // the recovered process without extending individual request budgets.
            if std::thread::Builder::new()
                .spawn(move || {
                    if let Some(status) = status {
                        diagnostic(format!("{trace} adapter=exited code={:?}", status.code()));
                    }
                    service.check_and_replace(exited, trace);
                })
                .is_err()
            {
                state.checking = false;
                drop(state);
                diagnostic(format!("{trace} recovery=worker_unavailable"));
                return false;
            }
        }
        let (state, _) = self
            .changed
            .wait_timeout_while(
                state,
                deadline.saturating_duration_since(Instant::now()),
                |s| s.checking && s.epoch == epoch,
            )
            .unwrap_or_else(|e| e.into_inner());
        state.epoch != epoch
    }

    fn ensure_initialized(
        &self,
        epoch: u64,
        key: String,
        explicit: bool,
        deadline: Instant,
        init: impl FnOnce() -> Result<Value, Failure>,
    ) -> Result<(), Failure> {
        let state = self.lock();
        let waiting = state.initialized.get(&key) == Some(&false);
        let (mut state, timed) = self
            .changed
            .wait_timeout_while(
                state,
                deadline.saturating_duration_since(Instant::now()),
                |s| s.epoch == epoch && s.initialized.get(&key) == Some(&false),
            )
            .unwrap_or_else(|e| e.into_inner());
        if timed.timed_out() {
            return Err(Failure::other(crate::localization::tr(
                "加载超时，请重试或更换站点",
            )));
        }
        if state.epoch != epoch {
            return Err(Self::session_lost());
        }
        if (!explicit || waiting) && state.initialized.get(&key) == Some(&true) {
            return Ok(());
        }
        state.initialized.insert(key.clone(), false);
        drop(state);
        let result = init();
        let mut state = self.lock();
        if state.epoch != epoch {
            return Err(Self::session_lost());
        }
        if result.is_ok() {
            state.initialized.insert(key, true);
        } else {
            state.initialized.remove(&key);
        }
        self.changed.notify_all();
        result.map(|_| ())
    }

    fn session_lost() -> Failure {
        Failure {
            transport: true,
            message: "JS 订阅服务已退出".into(),
        }
    }

    fn request_once(
        &self,
        epoch: u64,
        site: &Site,
        route: &str,
        body: &Value,
        trace: Trace,
    ) -> Result<Value, Failure> {
        let deadline = trace.deadline();
        let (base, origins) = {
            let mut state = self.lock();
            if state.epoch != epoch || state.session.child.try_wait().ok().flatten().is_some() {
                return Err(Self::session_lost());
            }
            (state.session.base.clone(), state.previous_bases.clone())
        };
        let (original, path) = site
            .api
            .split_once("/spider/")
            .ok_or_else(|| Failure::other("JS 服务未返回站点配置"))?;
        let api = format!("{base}/spider/{path}");
        let send = |name, data: &Value| {
            if self.lock().epoch != epoch {
                return Err(Self::session_lost());
            }
            if origins.is_empty() && original == base {
                return post(&api, name, data, trace);
            }
            let mut previous: Vec<&str> = origins.iter().map(String::as_str).collect();
            previous.push(original);
            post(
                &api,
                name,
                &stations::rebase_from(data, &previous, &base),
                trace,
            )
        };
        if epoch == 0 {
            return send(route, body);
        }
        // After recovery the UI may still remember that the old adapter was
        // initialized. Coalesce concurrent first requests per site and route.
        self.ensure_initialized(
            epoch,
            format!("{}\n{path}", site.key),
            route == "init",
            deadline,
            || {
                if route == "init" {
                    send(route, body)
                } else {
                    send("init", &init_body(&site.ext))
                }
            },
        )?;
        if route == "init" {
            Ok(Value::Null)
        } else {
            send(route, body)
        }
    }

    pub(super) fn request(
        self: &Arc<Self>,
        site: &Site,
        route: &str,
        body: &Value,
        trace: Trace,
    ) -> Result<Value, String> {
        let (epoch, pid, started, base) = {
            let state = self.lock();
            (
                state.epoch,
                state.session.child.id(),
                state.session.started,
                state.session.base.clone(),
            )
        };
        match self.request_once(epoch, site, route, body, trace) {
            Ok(value) => Ok(value),
            Err(failure) => {
                diagnostic(format!(
                    "{trace} node={pid} local={} uptime_ms={} epoch={epoch} transport={} expired={}",
                    local_endpoint(&base),
                    started.elapsed().as_millis(),
                    failure.transport,
                    Instant::now() >= trace.deadline()
                ));
                if !failure.transport
                    || !self.recover(epoch, trace)
                    || Instant::now() >= trace.deadline()
                {
                    return Err(failure.message);
                }
                let (current, node) = {
                    let state = self.lock();
                    (state.epoch, state.session.child.id())
                };
                let result = self.request_once(current, site, route, body, trace);
                diagnostic(format!(
                    "{trace} node={node} epoch={current} retry={}",
                    if result.is_ok() { "ok" } else { "failed" }
                ));
                result.map_err(|e| e.message)
            }
        }
    }
}

#[cfg(test)]
mod tests;
