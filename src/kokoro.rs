//! Optional offline Kokoro speech model. Only the install button enables downloads.
mod portable;

use crate::{
    localization::tr,
    speech_component::{self, Engine, run_checked},
    third_party::{self, install_progress::Shared},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const MODEL: &str = "kokoro-multi-lang-v1_1";
const URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_1.tar.bz2";
// k2-fsa/sherpa-onnx release asset 677613419. Do not accept a replacement under the same name.
const PACKAGE_SIZE: u64 = 364_855_331;
const SHA256: &str = "b78e1ac42b852e839cceaafbe88f66806bf5860992d1d7b9a3f2ad1198427aed";
const WORKER: &str = include_str!("kokoro_worker.py");
const INSTALL_HINT: &str = "请先在第三方支持中安装 Kokoro 朗读组件。";
const REQUIRED: &[&str] = &[
    "model.onnx",
    "voices.bin",
    "tokens.txt",
    "lexicon-us-en.txt",
    "lexicon-zh.txt",
];

fn component_path() -> Result<PathBuf, String> {
    Ok(third_party::component_root()?.join(MODEL))
}

fn complete(path: &Path) -> bool {
    REQUIRED
        .iter()
        .all(|name| fs::symlink_metadata(path.join(name)).is_ok_and(|m| m.is_file() && m.len() > 0))
}

fn installed_paths() -> Result<(PathBuf, PathBuf), String> {
    let root = component_path()?;
    let model = root.join("model");
    let runtime = root.join("runtime");
    if !root.join("ready").is_file()
        || !runtime.join("python.exe").is_file()
        || !runtime.join("python313.dll").is_file()
        || !runtime.join("sherpa_onnx").is_dir()
        || !complete(&model)
    {
        return Err(tr(INSTALL_HINT).into());
    }
    Ok((runtime, model))
}

/// A lightweight local status check, without starting Python or contacting a server.
pub(crate) fn ready() -> bool {
    installed_paths().is_ok()
}

fn python(runtime: &Path) -> Result<Command, String> {
    speech_component::python(runtime, Engine::Kokoro)
}

fn command(runtime: &Path, model: &Path) -> Result<Command, String> {
    let mut cmd = python(runtime)?;
    cmd.arg(WORKER).arg(runtime).arg(model);
    Ok(cmd)
}

pub(crate) fn worker_command() -> Result<Command, String> {
    let (runtime, model) = installed_paths()?;
    command(&runtime, &model)
}

pub(crate) fn check(progress: &Shared) -> Result<PathBuf, String> {
    let (runtime, model) = installed_paths()?;
    verify(&runtime, &model, progress)?;
    Ok(model)
}

fn verify(runtime: &Path, model: &Path, progress: &Shared) -> Result<(), String> {
    progress.phase(5);
    if !complete(model) {
        return Err(tr("组件压缩包内容无效").into());
    }
    run_checked(
        command(runtime, model)?.arg("--check"),
        "Kokoro 朗读校验失败。",
    )
}

// Only stream ordinary files from the pinned model directory into a fresh staging
// directory. Never restore archive links, device nodes, file permissions or paths.
const UNPACK: &str = r#"
import os, pathlib, re, shutil, sys, tarfile
source, folder, expected = sys.argv[1:]
folder = pathlib.Path(folder)
folder.mkdir()
reserved = getattr(os.path, 'isreserved', lambda name: pathlib.PureWindowsPath(name).is_reserved())
total = 0
with tarfile.open(source, 'r|bz2') as tar:
    for i, entry in enumerate(tar):
        parts = pathlib.PurePosixPath(entry.name).parts
        if (i >= 8192 or not parts or parts[0] != expected or
            not (entry.isdir() or entry.isfile()) or entry.issparse() or entry.size < 0):
            raise ValueError('invalid archive member')
        for part in parts[1:]:
            if (part in ('.', '..') or part.endswith((' ', '.')) or
                re.search(r'[\x00-\x1f<>:"\\|?*]', part) or
                reserved(part)):
                raise ValueError('invalid archive path')
        total += entry.size
        if total > 768 * 1024**2:
            raise ValueError('unpacked model too large')
        target = folder.joinpath(*parts[1:])
        if entry.isdir():
            target.mkdir(exist_ok=True, parents=True)
            continue
        target.parent.mkdir(exist_ok=True, parents=True)
        with tar.extractfile(entry) as source_file, target.open('xb') as dest:
            shutil.copyfileobj(source_file, dest, 1024**2)
            if dest.tell() != entry.size:
                raise ValueError('incomplete file')
"#;

fn error(e: std::io::Error) -> String {
    e.to_string()
}

fn publish(stage: &Path, target: &Path) -> Result<(), String> {
    speech_component::publish(stage, target, SHA256)
}

pub(crate) fn install(progress: &Shared) -> Result<PathBuf, String> {
    let target = component_path()?;
    third_party::installer::with_model_package(URL, SHA256, PACKAGE_SIZE, progress, |file, dir| {
        let stage = dir.join("package");
        let runtime = stage.join("runtime");
        let model = stage.join("model");
        fs::create_dir(&stage).map_err(error)?;
        fs::create_dir(&runtime).map_err(error)?;
        portable::install(&runtime, progress)?;
        run_checked(
            python(&runtime)?
                .arg(UNPACK)
                .arg(file)
                .arg(&model)
                .arg(MODEL),
            "组件压缩包内容无效",
        )?;
        verify(&runtime, &model, progress)?;
        publish(&stage, &target)?;
        Ok(target)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishing_requires_a_managed_destination_and_preserves_the_previous_model() {
        let root = std::env::temp_dir().join(format!(
            "unity-kokoro-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let stage = root.join("new");
        let target = root.join(MODEL);
        fs::create_dir(&root).unwrap();
        fs::create_dir(&stage).unwrap();
        fs::create_dir(&target).unwrap();
        for name in REQUIRED {
            fs::write(stage.join(name), b"fixture").unwrap();
        }
        assert!(complete(&stage));
        fs::write(stage.join("tokens.txt"), []).unwrap();
        assert!(!complete(&stage));
        fs::write(stage.join("tokens.txt"), b"tokens").unwrap();
        fs::write(target.join("model.onnx"), b"existing").unwrap();
        assert!(publish(&stage, &target).is_err());
        assert_eq!(fs::read(target.join("model.onnx")).unwrap(), b"existing");
        fs::write(target.join("ready"), SHA256).unwrap();
        publish(&stage, &target).unwrap();
        assert_eq!(fs::read(stage.join("model.onnx")).unwrap(), b"existing");
        assert_eq!(fs::read(target.join("model.onnx")).unwrap(), b"fixture");
        fs::remove_dir_all(root).unwrap();
    }
}
