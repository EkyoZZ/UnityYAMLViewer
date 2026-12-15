//! Isolated Windows x64 inference runtime for the 12 Hz CustomVoice model.
use crate::{
    localization::tr,
    speech_component::unpack,
    third_party::{install_progress::Shared, installer::download_component_file},
};
use serde::Deserialize;
use std::{fs, path::Path};

// CPython's embeddable archive and PyPI /pypi/{project}/{version}/json
// urls[].{url,size,digests.sha256} for CPython 3.13 on win_amd64.
// CUDA replaces only torch and torchaudio. Hashes are from the PyTorch
// /whl/cu126/{torch,torchaudio}/ indexes and sizes from the linked files' HEAD.
// Only inference dependencies: no Gradio demo, remote Hub transport or
// legacy 25 Hz SoX encoder. Never run pip, setup scripts or path hooks.
const MANIFEST: &str = include_str!("runtime-win64.json");
pub(super) const BYTES: u64 = 264_897_815;
pub(super) const CUDA_BYTES: u64 = 2_739_854_305;

#[derive(Deserialize)]
struct Manifest<'a> {
    #[serde(borrow)]
    common: Vec<Package<'a>>,
    #[serde(borrow)]
    cpu: [Package<'a>; 2],
    #[serde(borrow)]
    cuda: [Package<'a>; 2],
}

#[derive(Deserialize)]
struct Package<'a> {
    url: &'a str,
    bytes: u64,
    sha256: &'a str,
}

fn packages(cuda: bool) -> Result<Vec<Package<'static>>, String> {
    let mut manifest: Manifest<'static> =
        serde_json::from_str(MANIFEST).map_err(|e| e.to_string())?;
    manifest
        .common
        .extend(if cuda { manifest.cuda } else { manifest.cpu });
    Ok(manifest.common)
}

pub(super) fn complete(runtime: &Path) -> bool {
    fs::symlink_metadata(runtime).is_ok_and(|m| m.is_dir())
        && [
            "python.exe",
            "python313.dll",
            "python313.zip",
            "python313._pth",
            "torch/lib/torch_cpu.dll",
            "transformers/__init__.py",
            "qwen_tts/__init__.py",
        ]
        .iter()
        .all(|name| {
            fs::symlink_metadata(runtime.join(name)).is_ok_and(|m| m.is_file() && m.len() > 0)
        })
}

pub(super) fn cuda_complete(runtime: &Path) -> bool {
    complete(runtime)
        && ["torch/lib/torch_cuda.dll", "torch/lib/c10_cuda.dll"]
            .iter()
            .all(|name| {
                fs::symlink_metadata(runtime.join(name)).is_ok_and(|m| m.is_file() && m.len() > 0)
            })
}

fn error(e: std::io::Error) -> String {
    e.to_string()
}

pub(super) fn install(runtime: &Path, progress: &Shared, cuda: bool) -> Result<(), String> {
    let stage = runtime
        .parent()
        .ok_or_else(|| tr("组件压缩包路径无效").to_owned())?;
    if !fs::symlink_metadata(runtime).is_ok_and(|m| m.is_dir())
        || fs::read_dir(runtime).map_err(error)?.next().is_some()
    {
        return Err(tr("组件压缩包路径无效").into());
    }
    let archive = stage.join("qwen-runtime.archive");
    const GIB: u64 = 1024 * 1024 * 1024;
    let mut remaining = if cuda { 12 * GIB } else { 2 * GIB };
    for package in packages(cuda)? {
        if progress.cancel_requested() {
            return Err(tr("下载已取消。").into());
        }
        download_component_file(
            package.url,
            &archive,
            package.sha256,
            package.bytes,
            progress,
        )?;
        progress.phase(4);
        // Only the pinned CUDA torch archive needs the larger DLL allowance.
        let max_entry = if cuda && package.bytes > GIB {
            3 * GIB
        } else {
            GIB / 2
        };
        let result = unpack(&archive, runtime, &mut remaining, max_entry);
        let cleanup = fs::remove_file(&archive);
        result?;
        cleanup.map_err(error)?;
    }
    place_wheel_libraries(runtime).map_err(error)?;
    let ready = if cuda {
        cuda_complete(runtime)
    } else {
        complete(runtime)
    };
    if !ready {
        return Err(tr("Qwen3-TTS 运行时加载失败").into());
    }
    Ok(())
}

// Wheels may put importable modules in {distribution}-{version}.data.
// Only relocate library entries from the already validated staging tree.
// Leave optional headers, executables and metadata in their private folders.
fn place_wheel_libraries(runtime: &Path) -> std::io::Result<()> {
    for item in fs::read_dir(runtime)? {
        let item = item?;
        if !item.file_name().to_string_lossy().ends_with(".data") || !item.file_type()?.is_dir() {
            continue;
        }
        for folder in ["purelib", "platlib"] {
            let root = item.path().join(folder);
            if !root.try_exists()? || !fs::symlink_metadata(&root)?.is_dir() {
                continue;
            }
            for entry in fs::read_dir(root)? {
                let entry = entry?;
                let to = runtime.join(entry.file_name());
                if to.try_exists()? {
                    return Err(std::io::ErrorKind::AlreadyExists.into());
                }
                fs::rename(entry.path(), to)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_layout_keeps_scripts_private_and_rejects_overwrites() {
        let dir = std::env::temp_dir().join(format!(
            "unity-qwen-layout-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let data = dir.join("demo-1.0.data");
        for (folder, name) in [
            ("purelib", "language"),
            ("platlib", "native"),
            ("scripts", "tool"),
        ] {
            fs::create_dir_all(data.join(folder)).unwrap();
            fs::write(data.join(folder).join(name), b"existing").unwrap();
        }
        place_wheel_libraries(&dir).unwrap();
        assert!(dir.join("language").is_file() && dir.join("native").is_file());
        assert!(data.join("scripts/tool").is_file() && !dir.join("tool").exists());
        fs::write(data.join("purelib/native"), b"replacement").unwrap();
        assert_eq!(
            place_wheel_libraries(&dir).unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(dir.join("native")).unwrap(), b"existing");
        assert!(!complete(&dir));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn pinned_windows_cpu_dependencies() {
        let packages = packages(false).unwrap();
        assert_eq!(packages.iter().map(|p| p.bytes).sum::<u64>(), BYTES);
        assert!(
            packages[0]
                .url
                .starts_with("https://www.python.org/ftp/python/3.13.13/")
        );
        let mut seen = std::collections::HashSet::new();
        for package in &packages {
            assert!(package.bytes > 0 && package.sha256.len() == 64);
            assert!(package.sha256.bytes().all(|c| c.is_ascii_hexdigit()));
            let file = package.url.rsplit('/').next().unwrap();
            assert!(seen.insert(file));
            if !file.ends_with(".zip") {
                assert!(
                    package
                        .url
                        .starts_with("https://files.pythonhosted.org/packages/")
                );
                assert!(file.ends_with("-win_amd64.whl") || file.ends_with("-any.whl"));
            }
        }
        for file in [
            "python-3.13.13-embed-amd64.zip",
            "torch-2.9.1-cp313-cp313-win_amd64.whl",
            "torchaudio-2.9.1-cp313-cp313-win_amd64.whl",
            "qwen_tts-0.1.1-py3-none-any.whl",
            "transformers-4.57.3-py3-none-any.whl",
            "accelerate-1.12.0-py3-none-any.whl",
        ] {
            assert!(seen.contains(file), "{file}");
        }
    }

    #[test]
    fn pinned_cuda_runtime_replaces_only_the_two_pytorch_wheels() {
        let cpu = packages(false).unwrap();
        let cuda = packages(true).unwrap();
        assert_eq!(cpu.len(), cuda.len());
        assert_eq!(cuda.iter().map(|p| p.bytes).sum::<u64>(), CUDA_BYTES);
        let overrides: Vec<_> = cpu
            .iter()
            .zip(&cuda)
            .filter(|(a, b)| a.url != b.url)
            .collect();
        assert_eq!(overrides.len(), 2);
        for ((old, new), name) in overrides.into_iter().zip(["torch", "torchaudio"]) {
            assert!(
                old.url
                    .ends_with(&format!("/{name}-2.9.1-cp313-cp313-win_amd64.whl"))
            );
            assert_eq!(
                new.url,
                format!(
                    "https://download-r2.pytorch.org/whl/cu126/{name}-2.9.1%2Bcu126-cp313-cp313-win_amd64.whl"
                )
            );
            assert!(new.bytes > old.bytes && new.sha256.len() == 64);
            assert!(new.sha256.bytes().all(|c| c.is_ascii_hexdigit()));
            assert_ne!(new.sha256, old.sha256);
        }
    }
}
