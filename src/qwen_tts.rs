//! Qwen3-TTS 12 Hz 1.7B CustomVoice. Only explicit installation contacts a server.
mod model;
mod portable;

use crate::{
    localization::tr,
    speech_component::{self, Engine},
    third_party::{self, install_progress::Shared, installer::with_model_staging},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const FOLDER: &str = "qwen3-tts-1.7b-customvoice";
const WORKER: &str = include_str!("qwen_tts/worker.py");
const INSTALL_HINT: &str = "请先在第三方支持中安装 Qwen3-TTS 朗读组件。";

fn component_path() -> Result<PathBuf, String> {
    Ok(third_party::component_root()?.join(FOLDER))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Device {
    Cuda,
    Cpu,
}

impl Device {
    pub(crate) fn download_bytes(self) -> u64 {
        model::BYTES
            + match self {
                Self::Cuda => portable::CUDA_BYTES,
                Self::Cpu => portable::BYTES,
            }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Cuda => "GPU · NVIDIA CUDA",
            Self::Cpu => "CPU",
        }
    }

    fn configure(self, cmd: &mut Command) {
        if self == Self::Cuda {
            cmd.arg("--cuda");
        }
    }
}

fn detect() -> Result<Device, String> {
    Ok(
        if speech_component::has_adapter(|vendor, _| vendor == 0x10de)? {
            Device::Cuda
        } else {
            Device::Cpu
        },
    )
}

pub(crate) fn device() -> Result<Device, String> {
    static DEVICE: std::sync::OnceLock<Result<Device, String>> = std::sync::OnceLock::new();
    DEVICE.get_or_init(detect).clone()
}

fn installed() -> Result<PathBuf, String> {
    let dir = component_path()?;
    if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir())
        || !fs::read(dir.join("ready")).is_ok_and(|v| v == model::REVISION.as_bytes())
        || !portable::complete(&dir.join("runtime"))
        || (device()? == Device::Cuda && !portable::cuda_complete(&dir.join("runtime")))
        || !model::complete(&dir.join("model"))
    {
        return Err(tr(INSTALL_HINT).into());
    }
    Ok(dir)
}

pub(crate) fn ready() -> bool {
    installed().is_ok()
}

fn command(dir: &Path) -> Result<Command, String> {
    let runtime = dir.join("runtime");
    let mut cmd = speech_component::python(&runtime, Engine::Qwen3)?;
    cmd.arg(WORKER).arg(&runtime).arg(dir.join("model"));
    device()?.configure(&mut cmd);
    Ok(cmd)
}

pub(crate) fn worker_command() -> Result<Command, String> {
    command(&installed()?)
}

fn verify(dir: &Path, progress: &Shared) -> Result<(), String> {
    progress.phase(5);
    progress.log(tr("正在本机加载 Qwen3-TTS 并试合成短句…"));
    speech_component::run_checked(command(dir)?.arg("--check"), "Qwen3-TTS 朗读校验失败。")
}

pub(crate) fn check(progress: &Shared) -> Result<PathBuf, String> {
    let _guard = speech_component::acquire_model(false)?;
    let dir = installed()?;
    verify(&dir, progress)?;
    Ok(dir)
}

pub(crate) fn install(progress: &Shared) -> Result<PathBuf, String> {
    let _guard = speech_component::acquire_model(false)?;
    let target = component_path()?;
    let device = device()?;
    let progress = progress.group(device.download_bytes());
    with_model_staging(|temp| {
        let stage = temp.join("package");
        let runtime = stage.join("runtime");
        fs::create_dir(&stage).map_err(|e| e.to_string())?;
        fs::create_dir(&runtime).map_err(|e| e.to_string())?;
        portable::install(&runtime, &progress, device == Device::Cuda)?;
        model::install(&stage.join("model"), &progress)?;
        verify(&stage, &progress)?;
        speech_component::publish(&stage, &target, model::REVISION)?;
        Ok(target)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detected_adapter_and_runtime_arguments_agree() {
        for device in [Device::Cuda, Device::Cpu] {
            let mut cmd = Command::new("unused");
            device.configure(&mut cmd);
            assert_eq!(
                cmd.get_args().any(|s| s == "--cuda"),
                device == Device::Cuda
            );
        }
        assert!(Device::Cuda.download_bytes() > Device::Cpu.download_bytes());
        #[cfg(windows)]
        {
            let detected = device().unwrap();
            eprintln!("Qwen3-TTS device: {detected:?}");
            assert_eq!(detected, detect().unwrap());
        }
    }

    #[test]
    fn missing_runtime_never_falls_back_to_system_python() {
        let dir = std::env::temp_dir().join(format!("absent-qwen-runtime-{}", std::process::id()));
        assert!(command(&dir).is_err());
    }
}
