use super::*;
use crate::tvbox::{ServiceLease, parse_sites};
use serde_json::json;

// Real bootstrap and local Node process, no external source or user cache.
const ADAPTER: &str = r#"
const http = require('node:http');
const fs = require('node:fs');
module.exports.start = async config => {
    let hung = false;
    const initialized = new Map();
    const server = http.createServer(async (req,res) => {
        if (hung) return;
        const reply = value => res.end(JSON.stringify(value));
        if (req.url === '/config') return reply(config);
        const [, , site, route] = req.url.split('/');
        let text = '';
        for await (const data of req) text += data;
        const body = JSON.parse(text);
        if (body.trigger === 'hang') { hung = true; return; }
        if (body.trigger === 'fatal' && !fs.existsSync('crashed')) {
            fs.writeFileSync('crashed','1');
            setImmediate(() => { throw Object.assign(Error('https://PRIVATE/ user:PRIVATE'),{code:'ECONNRESET'}); });
            return;
        }
        if (body.trigger === 'slow') return;
        if (body.trigger === 'exit' && !fs.existsSync('exited')) {
            fs.writeFileSync('exited', '1'); process.exit(7);
        }
        if (body.trigger === 'deny') { res.statusCode = 403; return reply({message:'denied'}); }
        const base = 'http://127.0.0.1:' + process.env.PORT;
        if (route === 'init' && body.ext.backend === base + '/local') {
            initialized.set(site, (initialized.get(site) || 0) + 1);
            await new Promise(done => setTimeout(done, 25));
        }
        if (!initialized.has(site)) { res.statusCode = 409; return reply({message:'missing init'}); }
        reply({list:[], pid: process.pid, id: body.id, base, route, inits: initialized.get(site)});
    });
    await new Promise(done => server.listen(Number(process.env.PORT), done));
};
"#;
const CONFIG: &str = r#"
module.exports = {video:{sites:['a','b'].map(key => ({
    key, api:'/spider/' + key, ext:{backend:'http://127.0.0.1:' + process.env.PORT + '/local'}
}))}};
"#;

struct Fixture {
    sites: Vec<Site>,
    root: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "utv-recovery-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let source = root.join("demo.js");
        fs::write(&source, ADAPTER).unwrap();
        fs::write(root.join("demo.config.js"), CONFIG).unwrap();
        let service = Service::start_in(
            source.to_str().unwrap(),
            root.join("cache"),
            Path::new("node"),
            false,
            &AtomicBool::new(false),
            &|_| {},
        )
        .unwrap();
        let base = service.base();
        let lease = ServiceLease {
            _inner: Arc::new(service),
        };
        let mut sites = parse_sites(&config(&base).unwrap(), &base, false).unwrap();
        for site in &mut sites {
            site.lease = Some(lease.clone());
            site.initialize(4).unwrap();
        }
        Self { sites, root }
    }
    fn service(&self) -> &Arc<Service> {
        &self.sites[0].lease.as_ref().unwrap()._inner
    }
    fn wait_checked(&self) {
        let service = self.service();
        let (state, result) = service
            .changed
            .wait_timeout_while(service.lock(), Duration::from_secs(10), |s| s.checking)
            .unwrap();
        assert!(!result.timed_out());
        assert!(state.last_probe.is_some());
    }
    fn stop(&self) {
        let mut state = self.service().lock();
        state.session.child.kill().unwrap();
        state.session.child.wait().unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.sites.clear();
        assert_eq!(self.root.parent(), Some(std::env::temp_dir().as_path()));
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn concurrent_search_detail_and_play_share_one_recovery_after_exit() {
    let fixture = Fixture::new();
    let old = fixture.service().base();
    fixture.stop();
    fs::remove_file(fixture.root.join("demo.js")).unwrap();
    std::thread::scope(|scope| {
        let handles = ["search", "detail", "play", "home"]
            .into_iter()
            .enumerate()
            .map(|(i, route)| {
                let site = &fixture.sites[i % 2];
                let id = format!("{old}/movie");
                scope.spawn(move || site.request(route, &json!({"id":id}), 8).unwrap())
            })
            .collect::<Vec<_>>();
        for handle in handles {
            let value = handle.join().unwrap();
            assert_eq!(value["inits"], 1);
            assert_eq!(value["pid"], fixture.service().lock().session.child.id());
            assert_eq!(value["id"], format!("{}/movie", fixture.service().base()));
        }
    });
    assert_eq!(fixture.service().lock().epoch, 1);
    assert_eq!(fixture.service().lock().initialized.len(), 2);
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn unexpected_exit_during_request_retries_once_and_limits_repeated_crashes() {
    let fixture = Fixture::new();
    let site = &fixture.sites[0];
    let value = site
        .request("detail", &json!({"trigger":"exit"}), 8)
        .unwrap();
    assert_eq!(value["route"], "detail");
    assert_eq!(fixture.service().lock().epoch, 1);
    fixture.stop();
    assert!(site.request("search", &json!({}), 3).is_err());
    assert_eq!(fixture.service().lock().epoch, 1);
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn diagnostics_correlate_a_runtime_crash_with_recovery_without_secrets() {
    let fixture = Fixture::new();
    let old = local_endpoint(&fixture.service().base());
    let result = fixture.sites[0].request("search", &json!({"trigger":"fatal","wd":"PRIVATE"}), 8);
    assert_eq!(result.unwrap()["route"], "search");
    let log = diagnostics::TEST_LOG.lock().unwrap();
    let request = log
        .iter()
        .find(|line| {
            line.contains(&old) && line.contains("op=search") && line.contains("transport=true")
        })
        .expect("failed search details")
        .split_whitespace()
        .next()
        .unwrap();
    let related: Vec<_> = log
        .iter()
        .filter(|line| line.starts_with(&format!("{request} ")))
        .collect();
    assert!(
        log.iter()
            .any(|line| line.contains(&old) && line.contains("stage=runtime code=RESET"))
    );
    assert!(
        related
            .iter()
            .any(|line| line.contains("restart=recovered") && line.contains("new_local="))
    );
    assert!(related.iter().any(|line| line.contains("retry=ok")));
    assert!(log.iter().all(|line| !line.contains("PRIVATE")));
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn timed_out_request_restarts_unresponsive_adapter_in_background() {
    let fixture = Fixture::new();
    let old = local_endpoint(&fixture.service().base());
    let site = &fixture.sites[0];
    let started = Instant::now();
    assert!(
        site.request("detail", &json!({"trigger":"hang"}), 1)
            .is_err()
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    fixture.wait_checked();
    assert_eq!(fixture.service().lock().epoch, 1);
    {
        let log = diagnostics::TEST_LOG.lock().unwrap();
        for step in ["probe=1", "probe=2", "restart=recovered"] {
            assert!(
                log.iter()
                    .any(|line| line.contains(&old) && line.contains(step))
            );
        }
    }
    assert_eq!(
        fixture.sites[1].request("play", &json!({}), 4).unwrap()["route"],
        "play"
    );
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn forbidden_and_one_slow_spider_do_not_restart_healthy_service() {
    let fixture = Fixture::new();
    let site = &fixture.sites[0];
    assert!(
        site.request("play", &json!({"trigger":"deny"}), 3)
            .unwrap_err()
            .contains("403")
    );
    assert!(fixture.service().lock().last_probe.is_none());
    assert!(
        site.request("detail", &json!({"trigger":"slow"}), 1)
            .is_err()
    );
    fixture.wait_checked();
    assert!(fixture.service().lock().last_restart.is_none());
    assert!(fixture.sites[1].request("search", &json!({}), 4).is_ok());
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn corrupted_cache_cannot_replace_a_session_or_fetch_an_update_automatically() {
    let fixture = Fixture::new();
    let folder = fixture.service().lock().session.generation.clone();
    fs::write(
        fixture.root.join("cache").join(folder).join("index.cjs"),
        "invalid",
    )
    .unwrap();
    fixture.stop();
    assert!(fixture.sites[0].request("detail", &json!({}), 6).is_err());
    assert_eq!(fixture.service().lock().epoch, 0);
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn manual_reconnect_uses_verified_local_cache_before_updating_source() {
    let fixture = Fixture::new();
    let source = fixture.root.join("demo.js");
    fs::write(&source, "throw Error('do not load this update');").unwrap();
    let phases = Mutex::new(Vec::new());
    let fresh = Service::start_in(
        source.to_str().unwrap(),
        fixture.root.join("cache"),
        Path::new("node"),
        true,
        &AtomicBool::new(false),
        &|phase| phases.lock().unwrap().push(phase.to_owned()),
    )
    .unwrap();
    assert!(!fresh.offline);
    assert!(
        !phases
            .lock()
            .unwrap()
            .iter()
            .any(|p| p == "正在解析订阅地址…")
    );
    assert_ne!(fixture.service().base(), fresh.base());
    assert!(config(&fresh.base()).is_ok());
    fresh.remember_previous(fixture.service());
    let mut site = parse_sites(&config(&fresh.base()).unwrap(), &fresh.base(), false)
        .unwrap()
        .remove(0);
    let fresh = Arc::new(fresh);
    site.lease = Some(ServiceLease {
        _inner: fresh.clone(),
    });
    site.initialize(4).unwrap();
    let body = json!({"id":format!("{}/episode",fixture.service().base())});
    let value = site.request("play", &body, 4).unwrap();
    assert_eq!(value["id"], format!("{}/episode", fresh.base()));
}

#[test]
#[ignore = "requires Node.js 22+ on PATH"]
fn two_recoveries_rebase_intermediate_episode_and_original_parser_addresses() {
    let fixture = Fixture::new();
    let service = fixture.service();
    let site = &fixture.sites[0];
    let parser = json!({"playUrl":format!("json:{}/resolve?id=",service.base())});
    fixture.stop();
    site.request("detail", &json!({}), 8).unwrap();
    let episode = json!({"id":format!("{}/play?signature=abc",service.base())});
    service.lock().last_restart = Some(Instant::now() - RESTART_INTERVAL);
    fixture.stop();
    let value = site.request("play", &episode, 8).unwrap();
    assert_eq!(service.lock().epoch, 2);
    assert_eq!(
        value["id"],
        format!("{}/play?signature=abc", service.base())
    );
    assert_eq!(
        service.updated_urls(&parser).unwrap()["playUrl"],
        format!("json:{}/resolve?id=", service.base())
    );
}
