use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Read},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

pub(super) fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("UnityYAMLViewer/utvbox")
        .build()
        .map_err(|e| e.to_string())
}
fn bytes(response: reqwest::blocking::Response, limit: u64) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    response
        .error_for_status()
        .map_err(|e| e.to_string())?
        .take(limit + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > limit {
        return Err("响应文件过大".into());
    }
    Ok(data)
}
pub(super) fn json(response: reqwest::blocking::Response) -> Result<Value, String> {
    serde_json::from_slice(&bytes(response, 8 * 1024 * 1024)?).map_err(|e| e.to_string())
}
fn node_dir() -> Result<PathBuf, String> {
    Ok(crate::third_party::component_root()?.join("utvbox-node"))
}
pub(crate) fn node_path() -> Option<PathBuf> {
    let dir = node_dir().ok()?;
    if let Some(manual) = fs::read_to_string(dir.join("manual.txt")).ok().map(PathBuf::from).filter(|path| path.is_file()) { return Some(manual); }
    let path = dir.join("node.exe");
    if let Ok(expected) = fs::read_to_string(dir.join("sha256.txt")) {
        if let Ok(data) = fs::read(&path) {
            if format!("{:x}", Sha256::digest(data)) == expected.trim() {
                return Some(path);
            }
        }
    }
    None
}
pub(crate) fn select_node(path: &Path) -> Result<(), String> {
    let output = crate::media_tools::command(path)
        .arg("--version")
        .output()
        .map_err(|e| e.to_string())?;
    let version = String::from_utf8_lossy(&output.stdout);
    let major = version
        .trim()
        .strip_prefix('v')
        .and_then(|v| v.split('.').next())
        .and_then(|v| v.parse::<u32>().ok());
    if !output.status.success() || major.is_none_or(|v| v < 22) {
        return Err("请选择 Node.js 22 或更高版本".into());
    }
    let dir = node_dir()?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("manual.txt"), path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())
}
#[derive(Default)]
pub(crate) struct NodeDownload {
    pub downloaded: std::sync::atomic::AtomicU64,
    pub total: std::sync::atomic::AtomicU64,
}
pub(crate) fn install_node(progress: &NodeDownload) -> Result<(), String> {
    static INSTALL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = INSTALL.lock().map_err(|_| "Node.js 组件安装锁不可用")?;
    if node_path().is_some() {
        return Ok(());
    }
    let client = client()?;
    let releases = json(
        client
            .get("https://nodejs.org/dist/index.json")
            .send()
            .map_err(|e| e.to_string())?,
    )?;
    let version = releases
        .as_array()
        .and_then(|v| {
            v.iter()
                .find_map(|v| v["version"].as_str().filter(|v| v.starts_with("v22.")))
        })
        .ok_or("Node.js 22 版本信息无效")?;
    if !version
        .bytes()
        .all(|b| b.is_ascii_digit() || b == b'.' || b == b'v')
    {
        return Err("Node.js 版本信息无效".into());
    }
    let base = format!("https://nodejs.org/dist/{version}");
    let sums = bytes(
        client
            .get(format!("{base}/SHASUMS256.txt"))
            .send()
            .map_err(|e| e.to_string())?,
        1024 * 1024,
    )?;
    let sums = String::from_utf8(sums).map_err(|e| e.to_string())?;
    let archive_name = format!("node-{version}-win-x64.zip");
    let checksum = sums
        .lines()
        .find_map(|line| {
            let mut fields = line.split_whitespace();
            let hash = fields.next()?;
            (fields.next()? == archive_name
                && hash.len() == 64
                && hash.bytes().all(|v| v.is_ascii_hexdigit()))
            .then_some(hash)
        })
        .ok_or("Node.js 校验信息缺失")?;
    let response = client
            .get(format!("{base}/{archive_name}"))
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status().map_err(|e|e.to_string())?;
    let limit = 128 * 1024 * 1024;
    progress.total.store(response.content_length().unwrap_or(0), Ordering::Relaxed);
    let mut response = response.take(limit + 1);
    let mut archive = Vec::new();
    let mut chunk = [0_u8; 32 * 1024];
    loop {
        let count = response.read(&mut chunk).map_err(|e|e.to_string())?;
        if count == 0 {break;}
        archive.extend_from_slice(&chunk[..count]);
        progress.downloaded.store(archive.len() as u64, Ordering::Relaxed);
        if archive.len() as u64 > limit {return Err("响应文件过大".into());}
    }
    if format!("{:x}", Sha256::digest(&archive)) != checksum {
        return Err("Node.js SHA-256 校验失败".into());
    }
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(archive)).map_err(|e| e.to_string())?;
    let mut exe = Vec::new();
    archive
        .by_name(&format!("node-{version}-win-x64/node.exe"))
        .map_err(|e| e.to_string())?
        .take(128 * 1024 * 1024 + 1)
        .read_to_end(&mut exe)
        .map_err(|e| e.to_string())?;
    if exe.len() > 128 * 1024 * 1024 {
        return Err("Node.js 文件过大".into());
    }
    let mut license = Vec::new();
    archive
        .by_name(&format!("node-{version}-win-x64/LICENSE"))
        .map_err(|e| e.to_string())?
        .take(1024 * 1024 + 1)
        .read_to_end(&mut license)
        .map_err(|e| e.to_string())?;
    if license.len() > 1024 * 1024 {
        return Err("Node.js 许可文件过大".into());
    }
    let checksum = format!("{:x}", Sha256::digest(&exe));
    let dir = node_dir()?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("node.next.exe"), exe).map_err(|e| e.to_string())?;
    crate::playlist::replace(&dir.join("node.next.exe"), &dir.join("node.exe"))?;
    fs::write(dir.join("LICENSE.txt"), license).map_err(|e| e.to_string())?;
    fs::write(dir.join("sha256.txt"), checksum).map_err(|e| e.to_string())
}

pub(super) mod http_pool;
mod service;
pub(super) use service::Service;

// A session owns one adapter process. A Service survives a failed session.
struct Session {
    child: Child,
    started: Instant,
    base: String,
    resolved: String,
    offline: bool,
    generation: String,
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Session {
    fn launch(
        source: &str,
        root: &Path,
        node: &Path,
        cached: Option<&str>,
        deadline: Instant,
        cancel: &AtomicBool,
        progress: &dyn Fn(&str),
    ) -> Result<Self, String> {
        if cancel.load(Ordering::Relaxed) || Instant::now() >= deadline {
            return Err("JS 订阅服务启动超时".into());
        }
        fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let bootstrap = root.join("bootstrap.cjs");
        if fs::read(&bootstrap).as_deref().ok() != Some(include_bytes!("bootstrap.cjs")) {
            fs::write(&bootstrap, include_bytes!("bootstrap.cjs")).map_err(|e| format!("{e}\nwrite_bootstrap: {}", bootstrap.display()))?;
        }
        let listener = TcpListener::bind("127.0.0.1:0")
            .inspect_err(|e| diagnostic(format!("stage=bind os={:?}", e.raw_os_error())))
            .map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        drop(listener);
        let mut command = crate::media_tools::command(node);
        command
            .arg(&bootstrap)
            .arg(source)
            .arg(root)
            .arg(port.to_string())
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(expected) = cached {
            command.arg("--cached");
            if !expected.is_empty() {
                command.arg(expected);
            }
        }
        let child = command.spawn()
            .inspect_err(|e| diagnostic(format!("stage=node_spawn os={:?}", e.raw_os_error())))
            .map_err(|e| format!("{e}\nnode_spawn: {}\nworking_dir: {}", node.display(), root.display()))?;
        let mut service = Self {
            child,
            started: Instant::now(),
            base: format!("http://127.0.0.1:{port}"),
            resolved: String::new(),
            offline: false,
            generation: String::new(),
        };
        let stdout = service.child.stdout.take().ok_or("无法读取 JS 服务状态")?;
        let pid = service.child.id();
        let started = service.started;
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut window = Instant::now();
            let mut events = 0;
            loop {
                // Source logs are discarded; avoid allocating an unbounded log line.
                let mut line = Vec::new();
                match reader.by_ref().take(64 * 1024).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    _ => {
                        if let Some(payload) = line.strip_prefix(b"UTVBOX_DIAG ") {
                            // Continue after ready, when the startup receiver is gone.
                            // A provider can also write to stdout, so limit this channel.
                            if window.elapsed() >= Duration::from_secs(60) {
                                window = Instant::now();
                                events = 0;
                            }
                            if payload.len() <= 512 && events < 16 {
                                if let Some(event) = serde_json::from_slice(payload).ok()
                                    .and_then(|value| diagnostics::node_event(&value)) {
                                    diagnostic(format!("node={pid} local=127.0.0.1:{port} uptime_ms={} {event}",started.elapsed().as_millis()));
                                    events += 1;
                                }
                            }
                        } else if let Some(payload) = line
                            .strip_prefix(b"UTVBOX ")
                            .or_else(|| line.strip_prefix(b"UTVBOX_STATUS "))
                        {
                            if let Ok(value) = serde_json::from_slice::<Value>(payload) {
                                let _ = tx.send(value);
                            }
                        }
                    }
                }
            }
        }).map_err(|e| e.to_string())?;
        while Instant::now() < deadline {
            if cancel.load(Ordering::Relaxed) {
                return Err("影视工程已关闭".into());
            }
            if let Ok(value) = rx.recv_timeout(Duration::from_millis(250)) {
                if let Some(stage) = value["stage"].as_str().and_then(startup_stage) {
                    progress(stage);
                }
                if value["ready"].as_bool() == Some(true) {
                    service.resolved = value["resolved"].as_str().unwrap_or_default().to_owned();
                    service.offline = value["offline"].as_bool().unwrap_or(false);
                    service.generation = value["generation"].as_str().unwrap_or_default().to_owned();
                    return Ok(service);
                }
                if value.get("error").is_some() {
                    diagnostic(format!("startup failed node={pid} local=127.0.0.1:{port} cached={} elapsed_ms={}", cached.is_some(), started.elapsed().as_millis()));
                    return Err("JS 订阅刷新或启动失败，未找到可用缓存或服务不兼容".into());
                }
            }
            if let Some(status) = service.child.try_wait().map_err(|e| e.to_string())? {
                diagnostic(format!("startup exited pid={} code={:?}", service.child.id(), status.code()));
                return Err("JS 订阅服务已退出".into());
            }
        }
        diagnostic(format!("startup timeout pid={} cache={}", service.child.id(), cached.is_some()));
        Err("JS 订阅服务启动超时".into())
    }
}

fn startup_stage(stage: &str) -> Option<&'static str> {
    Some(match stage {
        "resolve" => "正在解析订阅地址…",
        "check" => "正在检查订阅更新…",
        "download" => "正在下载订阅更新…",
        "cached" => "正在恢复订阅缓存…",
        "start" => "正在启动订阅服务…",
        "verify" => "正在验证订阅服务…",
        _ => return None,
    })
}
pub(super) mod diagnostics;
use diagnostics::{Trace, cause, diagnostic};

pub(super) fn config(base: &str) -> Result<Value, String> {
    let trace = Trace::new("js", "config", base, 10);
    let local = local_endpoint(base);
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(10))
        .build()
        .inspect_err(|e| diagnostic(format!("{trace} local={local} stage=client{}",cause(e))))
        .map_err(|e| e.to_string())?;
    json(
        client
            .get(format!("{base}/config"))
            .send()
            .and_then(|response| response.error_for_status())
            .inspect_err(|e| diagnostic(format!("{trace} local={local} stage=send{}",cause(e))))
            .map_err(|e| e.to_string())?,
    ).inspect_err(|_| diagnostic(format!("{trace} local={local} stage=config_body")))
}

fn local_endpoint(api: &str) -> String {
    reqwest::Url::parse(api).ok()
        .filter(|url| url.host_str() == Some("127.0.0.1"))
        .and_then(|url| url.port_or_known_default())
        .map(|port| format!("127.0.0.1:{port}"))
        .unwrap_or_else(|| "-".into())
}
struct Failure {
    message: String,
    transport: bool,
}
impl Failure {
    fn other(message: impl ToString) -> Self {
        Self { message: message.to_string(), transport: false }
    }
}

fn post(
    api: &str,
    route: &str,
    body: &Value,
    trace: Trace,
) -> Result<Value, Failure> {
    let report = |detail: String| {
        diagnostic(format!("{trace} local={} step={} {detail}", local_endpoint(api), diagnostics::operation(route)));
    };
    let remaining = trace.deadline().saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        report("stage=deadline".into());
        return Err(Failure::other(crate::localization::tr("加载超时，请重试或更换站点")));
    }
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(remaining)
        .build()
        .inspect_err(|e| report(format!("stage=client{}", cause(e))))
        .map_err(Failure::other)?;
    let response = client
        .post(format!("{}/{route}", api.trim_end_matches('/')))
        .json(body)
        .send()
        .map_err(|error| {
            report(format!("stage=send{}", cause(&error)));
            Failure {
                transport: error.is_timeout() || error.is_connect() || error.is_request(),
                message: error.without_url().to_string(),
            }
        })?;
    let status = response.status();
    if route == "init" && (status.is_success() || status == reqwest::StatusCode::NOT_FOUND) {
        return Ok(Value::Null);
    }
    if !status.is_success() {
        let mut data = Vec::new();
        let read = response.take(64 * 1024).read_to_end(&mut data);
        let value = serde_json::from_slice::<Value>(&data).unwrap_or_default();
        report(format!("stage=response http={} bytes={} {}{}", status.as_u16(), data.len(),
            diagnostics::adapter_failure(&value).unwrap_or_default(),
            read.err().map(|e| cause(&e)).unwrap_or_default()));
        let message = value["message"]
            .as_str()
            .or_else(|| value["msg"].as_str())
            .unwrap_or_default();
        let sanitized = regex::Regex::new(r#"https?://[^\s<>\"']+"#)
            .unwrap()
            .replace_all(message, "[URL]")
            .chars()
            .filter(|ch| !ch.is_control())
            .take(300)
            .collect::<String>();
        return Err(Failure::other(if sanitized.is_empty() {
            format!(
                "{} HTTP {}",
                crate::localization::tr("源接口请求失败"),
                status.as_u16()
            )
        } else {
            format!("{}（HTTP {}）", crate::localization::tr(&sanitized), status.as_u16())
        }));
    }
    const MAX: u64 = 8 * 1024 * 1024;
    let mut data = Vec::new();
    response.take(MAX + 1).read_to_end(&mut data).map_err(|e| {
        report(format!("stage=read http={} bytes={}{}", status.as_u16(), data.len(), cause(&e)));
        Failure { message: e.to_string(), transport: true }
    })?;
    if data.len() as u64 > MAX {
        report(format!("stage=body_too_large http={} limit={MAX}",status.as_u16()));
        return Err(Failure::other("响应文件过大"));
    }
    let value = serde_json::from_slice::<Value>(&data).map_err(|e| {
        report(format!("stage=decode http={} bytes={}{}", status.as_u16(), data.len(), cause(&e)));
        Failure::other(e)
    })?;
    if let Some(reason) = diagnostics::adapter_failure(&value) {
        report(format!("stage=adapter http={} {reason}",status.as_u16()));
    } else if matches!(route,"search"|"detail"|"category") && !value["list"].is_array() {
        report(format!("stage=adapter http={} missing_list=true",status.as_u16()));
    }
    Ok(value)
}

fn init_body(ext: &Value) -> Value {
    let ext = ext
        .as_str()
        .and_then(|v| serde_json::from_str::<Value>(v).ok())
        .unwrap_or_else(|| ext.clone());
    serde_json::json!({"ext":ext,"extend":ext})
}

pub(super) fn request(site: &super::Site, route: &str, body: &Value, seconds: u64) -> Result<Value, String> {
    let trace = Trace::new("js", route, &site.key, seconds);
    if let Some(lease) = &site.lease {
        lease._inner.request(site, route, body, trace)
    } else {
        post(&site.api, route, body, trace).map_err(|e| e.message)
    }
}

pub(super) fn initialize(site: &super::Site, seconds: u64) -> Result<(), String> {
    request(site, "init", &init_body(&site.ext), seconds).map(|_| ())
}
mod poster_cache;
pub(super) fn poster(url:&str)->Result<eframe::egui::ColorImage,String>{poster_cache::load(url)}
