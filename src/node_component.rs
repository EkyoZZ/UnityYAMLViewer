//! Shared Node.js installation and selection UI for TVBox and reading.
use crate::{localization::tr, tvbox::runtime};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::atomic::Ordering,
    sync::{Arc, Mutex, OnceLock, mpsc},
};

struct State {
    path: Option<PathBuf>,
    progress: Option<Arc<runtime::NodeDownload>>,
    receiver: Option<mpsc::Receiver<Result<(), String>>>,
    error: String,
}
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(State {
            path: runtime::node_path(),
            progress: None,
            receiver: None,
            error: String::new(),
        })
    })
}
fn poll(state: &mut State) {
    if let Some(result) = state.receiver.as_ref().and_then(|rx| match rx.try_recv() {
        Ok(result) => Some(result),
        Err(mpsc::TryRecvError::Disconnected) => Some(Err("Node.js 组件任务中断".into())),
        Err(mpsc::TryRecvError::Empty) => None,
    }) {
        state.receiver = None;
        state.progress = None;
        match result {
            Ok(()) => {
                state.path = runtime::node_path();
                state.error.clear();
            }
            Err(error) => state.error = error,
        }
    }
    if state.path.as_ref().is_some_and(|path| !path.is_file()) {
        state.path = runtime::node_path();
    }
}
pub(crate) fn path() -> Option<PathBuf> {
    let mut state = state().lock().ok()?;
    poll(&mut state);
    state.path.clone()
}
pub(crate) fn permission_flag(node: &std::path::Path) -> Result<&'static str, String> {
    static FLAGS: OnceLock<Mutex<std::collections::HashMap<PathBuf, &'static str>>> =
        OnceLock::new();
    let mut flags = FLAGS
        .get_or_init(Default::default)
        .lock()
        .map_err(|_| "Node.js版本锁不可用")?;
    if let Some(flag) = flags.get(node) {
        return Ok(*flag);
    }
    let output = crate::media_tools::command(node)
        .arg("--version")
        .output()
        .map_err(|e| format!("{e}\nnode_version: {}", node.display()))?;
    let version = String::from_utf8_lossy(&output.stdout);
    let version = semver::Version::parse(version.trim().trim_start_matches('v'))
        .map_err(|e| e.to_string())?;
    if !output.status.success() || version.major < 22 {
        return Err("请选择Node.js 22或更高版本".into());
    }
    let flag = if version.major == 22 && version.minor < 13 {
        "--experimental-permission"
    } else {
        "--permission"
    };
    flags.insert(node.into(), flag);
    Ok(flag)
}
/// Returns the shared installation error for the caller's status bar.
pub(crate) fn card(ui: &mut egui::Ui, busy: bool, description: &str) -> Option<String> {
    let mut state = state().lock().ok()?;
    poll(&mut state);
    egui::Frame::group(ui.style())
        .inner_margin(12)
        .show(ui, |ui| {
            ui.heading("Node.js");
            let pending = state.receiver.is_some();
            ui.add_enabled_ui(!busy && !pending, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if state.path.is_none() && ui.button(tr("下载 Node.js 组件")).clicked() {
                        let progress = Arc::new(runtime::NodeDownload::default());
                        let download = progress.clone();
                        let (tx, rx) = mpsc::channel();
                        let ctx = ui.ctx().clone();
                        std::thread::spawn(move || {
                            let _ = tx.send(runtime::install_node(&download));
                            ctx.request_repaint();
                        });
                        state.progress = Some(progress);
                        state.receiver = Some(rx);
                        state.error.clear();
                    }
                    if ui.button(tr("选择 Node.js…")).clicked() {
                        if let Some(node) = rfd::FileDialog::new()
                            .add_filter("Node.js", &["exe"])
                            .pick_file()
                        {
                            match runtime::select_node(&node) {
                                Ok(()) => {
                                    state.path = Some(node);
                                    state.error.clear();
                                }
                                Err(error) => state.error = error,
                            }
                        }
                    }
                })
            });
            if let Some(progress) = &state.progress {
                let downloaded = progress.downloaded.load(Ordering::Relaxed);
                let total = progress.total.load(Ordering::Relaxed);
                let fraction = if total > 0 {
                    (downloaded as f64 / total as f64).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };
                let amount = if total > 0 {
                    format!(
                        "{:.1} / {:.1} MiB",
                        downloaded as f64 / 1048576.0,
                        total as f64 / 1048576.0
                    )
                } else {
                    format!("{:.1} MiB", downloaded as f64 / 1048576.0)
                };
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .desired_width(ui.available_width().min(480.0))
                        .animate(total == 0)
                        .text(format!("{} · {amount}", tr("正在下载 Node.js…"))),
                );
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            if let Some(node) = &state.path {
                ui.label(tr("Node.js 已就绪"));
                ui.weak(node.display().to_string());
            }
            ui.hyperlink_to(
                tr("组件来源与许可"),
                "https://github.com/nodejs/node/blob/main/LICENSE",
            );
            ui.weak(description);
        });
    (!state.error.is_empty()).then(|| state.error.clone())
}
