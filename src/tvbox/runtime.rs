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
pub(super) fn node_path() -> Option<PathBuf> {
    let dir = node_dir().ok()?;
    let path = dir.join("node.exe");
    if let Ok(expected) = fs::read_to_string(dir.join("sha256.txt")) {
        if let Ok(data) = fs::read(&path) {
            if format!("{:x}", Sha256::digest(data)) == expected.trim() {
                return Some(path);
            }
        }
    }
    // A manually selected executable is explicit user configuration.
    let path = fs::read_to_string(dir.join("manual.txt"))
        .ok()
        .map(PathBuf::from)?;
    path.is_file().then_some(path)
}
pub(super) fn select_node(path: &Path) -> Result<(), String> {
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
pub(super) fn install_node() -> Result<(), String> {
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
    let archive = bytes(
        client
            .get(format!("{base}/{archive_name}"))
            .send()
            .map_err(|e| e.to_string())?,
        128 * 1024 * 1024,
    )?;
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

pub(super) struct Service {
    child: Child,
    pub base: String,
    pub resolved: String,
    pub offline: bool,
}
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Service {
    pub fn start(
        source: &str,
        project: &Path,
        node: &Path,
        cancel: &AtomicBool,
        progress: &dyn Fn(&str),
    ) -> Result<Self, String> {
        Self::start_once(source, project, node, false, cancel, progress).or_else(|error| {
            if cancel.load(Ordering::Relaxed) {
                Err(error)
            } else {
                Self::start_once(source, project, node, true, cancel, progress)
            }
        })
    }
    fn start_once(
        source: &str,
        project: &Path,
        node: &Path,
        cached: bool,
        cancel: &AtomicBool,
        progress: &dyn Fn(&str),
    ) -> Result<Self, String> {
        let canonical = fs::canonicalize(project).map_err(|e| e.to_string())?;
        let key = format!(
            "{:x}",
            Sha256::digest(format!("{}\n{source}", canonical.display()).as_bytes())
        );
        let root = crate::third_party::component_root()?
            .join("utvbox-sources")
            .join(key);
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let bootstrap = root.join("bootstrap.cjs");
        fs::write(&bootstrap, include_str!("bootstrap.cjs")).map_err(|e| e.to_string())?;
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        drop(listener);
        let mut command = crate::media_tools::command(node);
        command
            .arg(&bootstrap)
            .arg(source)
            .arg(&root)
            .arg(port.to_string())
            .current_dir(&root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if cached {
            command.arg("--cached");
        }
        let child = command.spawn().map_err(|e| e.to_string())?;
        let mut service = Self {
            child,
            base: format!("http://127.0.0.1:{port}"),
            resolved: String::new(),
            offline: false,
        };
        let stdout = service.child.stdout.take().ok_or("无法读取 JS 服务状态")?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                // Source logs are discarded; avoid allocating an unbounded log line.
                let mut line = Vec::new();
                match reader.by_ref().take(64 * 1024).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    _ => {
                        if let Some(payload) = line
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
        });
        let deadline = Instant::now() + Duration::from_secs(110);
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
                    return Ok(service);
                }
                if value.get("error").is_some() {
                    return Err("JS 订阅刷新或启动失败，未找到可用缓存或服务不兼容".into());
                }
            }
            if service
                .child
                .try_wait()
                .map_err(|e| e.to_string())?
                .is_some()
            {
                return Err("JS 订阅服务已退出".into());
            }
        }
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
pub(super) fn config(service: &Service) -> Result<Value, String> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    json(
        client
            .get(format!("{}/config", service.base))
            .send()
            .map_err(|e| e.to_string())?,
    )
}
pub(super) fn request(api: &str, route: &str, body: &Value) -> Result<Value, String> {
    request_timeout(api, route, body, 25)
}
pub(super) fn request_timeout(
    api: &str,
    route: &str,
    body: &Value,
    seconds: u64,
) -> Result<Value, String> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(seconds))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .post(format!("{}/{route}", api.trim_end_matches('/')))
        .json(body)
        .send()
        .map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        let mut data = Vec::new();
        let _ = response.take(64 * 1024).read_to_end(&mut data);
        let value = serde_json::from_slice::<Value>(&data).unwrap_or_default();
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
        return Err(if sanitized.is_empty() {
            format!(
                "{} HTTP {}",
                crate::localization::tr("源接口请求失败"),
                status.as_u16()
            )
        } else {
            format!("{}（HTTP {}）", sanitized, status.as_u16())
        });
    }
    json(response)
}
pub(super) fn initialize(api: &str, ext: &Value) -> Result<(), String> {
    initialize_timeout(api, ext, 25)
}
pub(super) fn initialize_timeout(api: &str, ext: &Value, seconds: u64) -> Result<(), String> {
    let ext = ext
        .as_str()
        .and_then(|v| serde_json::from_str::<Value>(v).ok())
        .unwrap_or_else(|| ext.clone());
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(seconds))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .post(format!("{}/init", api.trim_end_matches('/')))
        .json(&serde_json::json!({"ext":ext,"extend":ext}))
        .send()
        .map_err(|e| e.to_string())?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(());
    }
    response
        .error_for_status()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
pub(super) fn poster(url: &str) -> Result<eframe::egui::ColorImage, String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Unsupported poster URL".into());
    }
    let data = bytes(
        client()?.get(parsed).send().map_err(|e| e.to_string())?,
        8 * 1024 * 1024,
    )?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader
        .decode()
        .map_err(|e| e.to_string())?
        .thumbnail(280, 420)
        .to_rgba8();
    Ok(eframe::egui::ColorImage::from_rgba_unmultiplied(
        [decoded.width() as usize, decoded.height() as usize],
        decoded.as_raw(),
    ))
}
