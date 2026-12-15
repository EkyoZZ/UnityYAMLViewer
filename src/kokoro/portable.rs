//! Private Windows x64 runtime. No Python installation, pip or registry changes.
use crate::{
    localization::tr,
    third_party::{install_progress::Shared, installer::with_model_package},
};
use std::{fs, path::Path};

struct Package {
    url: &'static str,
    bytes: u64,
    sha256: &'static str,
}

// python.org/downloads/release/python-31313/ and python.org/ftp/python/3.13.13/
// PyPI /pypi/{project}/{version}/json, urls[].{url,size,digests.sha256}.
const PACKAGES: &[Package] = &[
    Package {
        url: "https://www.python.org/ftp/python/3.13.13/python-3.13.13-embed-amd64.zip",
        bytes: 10_950_201,
        sha256: "8766a8775746235e23cf5aee5027ab1060bb981d93110577adcf3508aa0cbd55",
    },
    Package {
        url: "https://files.pythonhosted.org/packages/68/ea/8f02cc34c19d956697dda2f2c470c14cd6b7af77f3ae855c514a86039b68/sherpa_onnx_core-2.0.1-py3-none-win_amd64.whl",
        bytes: 16_663_244,
        sha256: "08890e9ea23ed2f59f81d5840c63b6b5cc8674d0f6e48d9069126a848aa0e022",
    },
    Package {
        url: "https://files.pythonhosted.org/packages/14/f1/b6460d62b670a08ec5bd4e8efc678378473e438274817fa8a7d6096f9eba/sherpa_onnx-2.0.1-cp313-cp313-win_amd64.whl",
        bytes: 2_179_778,
        sha256: "9b3a0f2b97cd300747a44a78f134e729afe45ae627e7110e764710235b1828c9",
    },
    Package {
        url: "https://files.pythonhosted.org/packages/0c/88/e2eaa6cffb115b85ed7c7c87775cb8bcf0816816bc98ca8dbfa2ee33fe6e/numpy-2.3.5-cp313-cp313-win_amd64.whl",
        bytes: 12_779_090,
        sha256: "00dc4e846108a382c5869e77c6ed514394bdeb3403461d25a829711041217d5b",
    },
];

pub(super) fn install(path: &Path, progress: &Shared) -> Result<(), String> {
    if !fs::symlink_metadata(path).map_err(super::error)?.is_dir()
        || fs::read_dir(path).map_err(super::error)?.next().is_some()
    {
        return Err(tr("组件压缩包路径无效").into());
    }
    let mut remaining = 512 * 1024 * 1024;
    for package in PACKAGES {
        with_model_package(
            package.url,
            package.sha256,
            package.bytes,
            progress,
            |file, _| {
                crate::speech_component::unpack(file, path, &mut remaining, 128 * 1024 * 1024)
            },
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_packages_are_pinned() {
        assert_eq!(PACKAGES.iter().map(|p| p.bytes).sum::<u64>(), 42_572_313);
        for package in PACKAGES {
            assert!(
                package
                    .url
                    .starts_with("https://www.python.org/ftp/python/")
                    || package
                        .url
                        .starts_with("https://files.pythonhosted.org/packages/")
            );
            assert_eq!(package.sha256.len(), 64);
            assert!(package.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }
}
