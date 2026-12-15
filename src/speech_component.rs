//! Offline narration engines share installation UI and isolated runtime handling.
use crate::{
    auto_subtitle,
    localization::tr,
    third_party::{self, install_progress::Shared},
};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Mutex, MutexGuard, mpsc},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Engine {
    #[default]
    Kokoro,
    Qwen3,
}

impl Engine {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Kokoro => "Kokoro",
            Self::Qwen3 => "Qwen3-TTS 1.7B",
        }
    }

    pub(crate) fn ready(self) -> bool {
        match self {
            Self::Kokoro => crate::kokoro::ready(),
            Self::Qwen3 => crate::qwen_tts::ready(),
        }
    }
}

// Inspect all adapters, including a discrete GPU behind an integrated one.
#[cfg(windows)]
pub(crate) fn has_adapter(matches: impl Fn(u32, usize) -> bool) -> Result<bool, String> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ERROR_NOT_FOUND, IDXGIFactory1,
    };
    // SAFETY: DXGI owns the returned COM handles. GetDesc1 receives a
    // writable, initialized descriptor that lives for the entire call.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(|e| e.to_string())?;
        let mut index = 0;
        loop {
            match factory.EnumAdapters1(index) {
                Ok(adapter) => {
                    let mut desc = DXGI_ADAPTER_DESC1::default();
                    adapter.GetDesc1(&mut desc).map_err(|e| e.to_string())?;
                    if matches(desc.VendorId, desc.DedicatedVideoMemory) {
                        return Ok(true);
                    }
                }
                Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => return Ok(false),
                Err(e) => return Err(e.to_string()),
            }
            index += 1;
        }
    }
}

#[cfg(not(windows))]
pub(crate) fn has_adapter(_: impl Fn(u32, usize) -> bool) -> Result<bool, String> {
    Err("Windows x64".to_owned())
}

// The playback thread retains ownership even while another thread is
// blocked reading stdout. Cancellation must interrupt a pending read.
pub(crate) struct Worker(pub Child);
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// Reuse only after a *complete* preview or chapter. Nothing can be waiting
// in either pipe then. A stopped, hidden or failed player never checks in.
static MODEL_USE: Mutex<Option<(Instant, Worker)>> = Mutex::new(None);
const KEEP_WARM: Duration = Duration::from_secs(30);
pub(crate) struct ModelLease(MutexGuard<'static, Option<(Instant, Worker)>>);

impl ModelLease {
    pub(crate) fn take_qwen(&mut self) -> Option<Worker> {
        let (since, mut worker) = self.0.take()?;
        if since.elapsed() < KEEP_WARM && matches!(worker.0.try_wait(), Ok(None)) {
            Some(worker)
        } else {
            None
        }
    }
    pub(crate) fn park_qwen(&mut self, worker: Worker) {
        let parked = Instant::now();
        // Do not let a timer for an earlier preview kill a later session.
        if std::thread::Builder::new()
            .name("qwen-idle".into())
            .spawn(move || {
                std::thread::sleep(KEEP_WARM);
                if let Ok(mut slot) = MODEL_USE.try_lock()
                    && slot.as_ref().is_some_and(|(since, _)| *since == parked)
                {
                    slot.take();
                }
            })
            .is_ok()
        {
            *self.0 = Some((parked, worker));
        }
    }
}

// Give a cancelled reader time to terminate before starting a new model.
pub(crate) fn acquire_model(reuse_qwen: bool) -> Result<ModelLease, String> {
    for _ in 0..50 {
        if let Ok(mut guard) = MODEL_USE.try_lock() {
            if !reuse_qwen {
                guard.take();
            }
            return Ok(ModelLease(guard));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Err(tr("朗读引擎正在使用中，请稍后重试。").into())
}

pub(crate) fn python(runtime: &Path, engine: Engine) -> Result<Command, String> {
    let files = [
        "python.exe",
        "python313.dll",
        "python313.zip",
        "python313._pth",
    ];
    if !files.iter().all(|name| {
        fs::symlink_metadata(runtime.join(name)).is_ok_and(|m| m.is_file() && m.len() > 0)
    }) {
        return Err(tr(match engine {
            Engine::Kokoro => "Kokoro 运行时加载失败",
            Engine::Qwen3 => "Qwen3-TTS 运行时加载失败",
        })
        .into());
    }
    // Only the private embedded runtime is eligible. Never probe system Python
    // or inherit a Python environment from a different desktop application.
    let mut cmd = crate::media_tools::command(runtime.join("python.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000 | 0x00004000);
    }
    // Only Qwen imports thousands of PyTorch modules on every start. Keep
    // their ordinary bytecode cache next to the private installed libraries.
    if engine != Engine::Qwen3 {
        cmd.arg("-B");
    }
    cmd.current_dir(runtime)
        .env_remove("PYTHONHOME")
        .env_remove("PYTHONPATH")
        .env("OMP_WAIT_POLICY", "PASSIVE")
        .env("KMP_BLOCKTIME", "0")
        .args(["-I", "-u", "-X", "utf8", "-c"]);
    Ok(cmd)
}

pub(crate) fn run_checked(cmd: &mut Command, message: &str) -> Result<(), String> {
    let output = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|e| format!("{} {e}", tr(message)))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{} ({})\n{}",
            tr(message),
            output.status,
            tr(detail.trim())
        ));
    }
    Ok(())
}

fn error(e: std::io::Error) -> String {
    e.to_string()
}

pub(crate) fn publish(stage: &Path, target: &Path, marker: &str) -> Result<(), String> {
    fs::write(stage.join("ready"), marker).map_err(error)?;
    if !target.try_exists().map_err(error)? {
        return fs::rename(stage, target).map_err(error);
    }
    // Never replace an unrelated directory. Keep the prior model outside the
    // disposable staging directory until the new one is in place.
    if !fs::symlink_metadata(target).map_err(error)?.is_dir()
        || fs::read(target.join("ready")).map_err(error)? != marker.as_bytes()
    {
        return Err(tr("组件记录无效").into());
    }
    let mut backup_name = target
        .file_name()
        .ok_or_else(|| tr("组件记录无效").to_owned())?
        .to_owned();
    backup_name.push(format!(".previous-{}", std::process::id()));
    let backup = target.with_file_name(backup_name);
    if backup.try_exists().map_err(error)? {
        return Err(format!("{} {}", tr("组件记录无效"), backup.display()));
    }
    fs::rename(target, &backup).map_err(error)?;
    if let Err(e) = fs::rename(stage, target) {
        fs::rename(&backup, target)
            .map_err(|restore| format!("{e}\n{restore}\n{}", backup.display()))?;
        return Err(error(e));
    }
    // The install workspace removes the old managed files on drop.
    let _ = fs::rename(backup, stage);
    Ok(())
}

// Check the original ZIP name before joining it to the staging directory.
// Windows also aliases trailing dots/spaces, device names and alternate streams.
fn valid_name(name: &str) -> bool {
    name.strip_suffix('/')
        .unwrap_or(name)
        .split('/')
        .all(|part| {
            if part.is_empty()
                || part.ends_with(['.', ' '])
                || part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                || part.chars().any(char::is_control)
            {
                return false;
            }
            let base = part
                .split('.')
                .next()
                .unwrap()
                .trim_end()
                .to_ascii_uppercase();
            !matches!(
                base.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            ) && !base
                .strip_prefix("COM")
                .or_else(|| base.strip_prefix("LPT"))
                .is_some_and(|tail| {
                    matches!(tail.as_bytes(), [b'0'..=b'9']) || matches!(tail, "¹" | "²" | "³")
                })
        })
}

pub(crate) fn unpack(
    file: &Path,
    path: &Path,
    remaining: &mut u64,
    max_entry: u64,
) -> Result<(), String> {
    let mut archive =
        zip::ZipArchive::new(fs::File::open(file).map_err(error)?).map_err(|e| e.to_string())?;
    if archive.is_empty() || archive.len() > 32_768 {
        return Err(tr("组件压缩包内容无效").into());
    }
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let name = entry.name();
        if !valid_name(name) || entry.is_symlink() || entry.enclosed_name().is_none() {
            return Err(tr("组件压缩包路径无效").into());
        }
        let dest = path.join(name);
        if entry.is_dir() {
            fs::create_dir_all(dest).map_err(error)?;
            continue;
        }
        let size = entry.size();
        if size > *remaining || size > max_entry {
            return Err(tr("组件解压大小超限").into());
        }
        *remaining -= size;
        fs::create_dir_all(dest.parent().unwrap()).map_err(error)?;
        let mut output =
            fs::File::create_new(dest).map_err(|e| format!("{}: {e}", entry.name()))?;
        let copied =
            std::io::copy(&mut entry.by_ref().take(size + 1), &mut output).map_err(error)?;
        if copied != size {
            return Err(tr("组件压缩包内容无效").into());
        }
    }
    Ok(())
}

#[derive(Default)]
pub(crate) struct Installer {
    job: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    progress: Shared,
    downloading: bool,
    result: Option<Result<PathBuf, String>>,
}

impl Installer {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, engine: Engine) {
        if let Some(result) = auto_subtitle::poll(&mut self.job) {
            self.result = Some(result);
        }
        let installed = engine.ready();
        let label = if installed { "重新安装" } else { "安装" };
        let (check, download) = third_party::component_header_actions(
            ui,
            tr(match engine {
                Engine::Kokoro => "Kokoro 本地朗读",
                Engine::Qwen3 => "Qwen3-TTS 1.7B 本地朗读",
            }),
            Some(installed),
            self.job.is_some(),
            Some((
                label,
                match engine {
                    Engine::Kokoro => true,
                    Engine::Qwen3 => crate::qwen_tts::device().is_ok(),
                },
            )),
            |_| {},
        );
        if check || download {
            self.result = None;
            self.progress = Shared::default();
            let progress = self.progress.clone();
            self.downloading = download;
            auto_subtitle::run(&mut self.job, ui.ctx(), move || match (engine, download) {
                (Engine::Kokoro, true) => crate::kokoro::install(&progress),
                (Engine::Kokoro, false) => crate::kokoro::check(&progress),
                (Engine::Qwen3, true) => crate::qwen_tts::install(&progress),
                (Engine::Qwen3, false) => crate::qwen_tts::check(&progress),
            });
        }
        let url = match engine {
            Engine::Kokoro => {
                ui.small(tr("中文小说离线朗读。安装时下载约 348 MiB 的模型包及独立运行环境，无需另装 Python。"));
                "https://huggingface.co/csukuangfj/kokoro-multi-lang-v1_1/tree/main"
            }
            Engine::Qwen3 => {
                match crate::qwen_tts::device() {
                    Ok(device) => {
                        ui.small(format!(
                            "{} · {} {:.2} GB",
                            device.label(),
                            tr("模型及独立运行环境合计下载约"),
                            device.download_bytes() as f64 / 1e9
                        ));
                        ui.small(tr(match device {
                                crate::qwen_tts::Device::Cuda => "优先使用 NVIDIA 显卡。请预留 15 GiB 磁盘空间，显存不足时停止朗读。",
                                crate::qwen_tts::Device::Cpu => "未检测到 NVIDIA 显卡，使用 CPU（最多 2 个推理线程），合成可能较慢。",
                            }));
                    }
                    Err(err) => {
                        ui.colored_label(ui.visuals().error_fg_color, err);
                    }
                }
                "https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice"
            }
        };
        ui.hyperlink_to(tr("组件来源与许可"), url);
        if self.job.is_some() {
            self.progress.show_for(ui, engine.label());
            if self.downloading && self.progress.can_cancel() && ui.button(tr("取消")).clicked() {
                self.progress.request_cancel();
            }
            ui.ctx().request_repaint_after(Duration::from_millis(150));
        } else if let Some(result) = &self.result {
            match result {
                Ok(path) if installed => {
                    ui.label(tr(match engine {
                        Engine::Kokoro => "Kokoro 朗读校验通过。",
                        Engine::Qwen3 => "Qwen3-TTS 朗读校验通过。",
                    }))
                    .on_hover_text(path.display().to_string());
                }
                Err(err) => {
                    ui.colored_label(ui.visuals().error_fg_color, err);
                    self.progress.show_log(ui);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_runtime_paths_and_rejects_windows_aliases() {
        for name in [
            "python313._pth",
            "numpy.libs/",
            "sherpa_onnx/lib/onnxruntime.dll",
        ] {
            assert!(valid_name(name), "{name}");
        }
        for name in [
            "", "../x", "a/../x", "/x", r"..\x", "C:/x", "data:ads", "a./x", "aux.txt", "COM1",
        ] {
            assert!(!valid_name(name), "{name}");
        }
    }
}
