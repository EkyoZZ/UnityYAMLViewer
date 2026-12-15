//! Accept only the same pinned model and tokenizer bytes from either Qwen repository.
use crate::{
    localization::tr,
    third_party::{install_progress::Shared, installer::download_component_file},
};
use std::{fs, path::Path};

const MODEL: &str = "Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice";
pub(super) const REVISION: &str = "0c0e3051f131929182e2c023b9537f8b1c68adfe";
const MODELSCOPE_REVISION: &str = "ae999bce1d1356e93686274865bc72744daab1a5";
pub(super) const BYTES: u64 = 4_520_159_586;

struct Asset {
    path: &'static str,
    bytes: u64,
    sha256: &'static str,
}

// Pin every inference file, including the nested speech tokenizer. Sizes and
// SHA-256 come from ModelScope's repo/files manifest. Both safetensors hashes
// also match the Git LFS pointers at the pinned Hugging Face revision.
const ASSETS: &[Asset] = &[
    Asset {
        path: "speech_tokenizer/configuration.json",
        bytes: 76,
        sha256: "6bc26d64eb5024b4d1dab5a52371958b429256d6c9d59787f1f5294a54e0cebd",
    },
    Asset {
        path: "preprocessor_config.json",
        bytes: 127,
        sha256: "efdde1022ea9d76928bf7a9cd53139138f5ba2e466e837f08f6105ab1af1c119",
    },
    Asset {
        path: "speech_tokenizer/preprocessor_config.json",
        bytes: 234,
        sha256: "fcb3805e597e786d4067706e602f6688524640f8d3396790e2e09b5942fcbdfb",
    },
    Asset {
        path: "generation_config.json",
        bytes: 245,
        sha256: "f1b90b4513f3b34c62851049e2492d7b4c5940daf1276f89c82b8ef04127f3aa",
    },
    Asset {
        path: "speech_tokenizer/config.json",
        bytes: 2_336,
        sha256: "ee65bb901c876664ab8707c487157aa1a6ee57c65969b28fb5ec9dc211e68167",
    },
    Asset {
        path: "config.json",
        bytes: 4_908,
        sha256: "17a07f527a1c25ea30b4e023a184482a23d3e279d697b1dc81b1bde498d29cf9",
    },
    Asset {
        path: "tokenizer_config.json",
        bytes: 7_344,
        sha256: "dc3c31c3bdaedd5016382bb3cbe07323026775ad51f5a4fb564505992ae4a670",
    },
    Asset {
        path: "merges.txt",
        bytes: 1_671_839,
        sha256: "599bab54075088774b1733fde865d5bd747cbcc7a547c5bc12610e874e26f5e3",
    },
    Asset {
        path: "vocab.json",
        bytes: 2_776_833,
        sha256: "ca10d7e9fb3ed18575dd1e277a2579c16d108e32f27439684afa0e10b1440910",
    },
    Asset {
        path: "speech_tokenizer/model.safetensors",
        bytes: 682_293_092,
        sha256: "836b7b357f5ea43e889936a3709af68dfe3751881acefe4ecf0dbd30ba571258",
    },
    Asset {
        path: "model.safetensors",
        bytes: 3_833_402_552,
        sha256: "38b1d5971bdbd982b561cccec982669a53b0537c3cf5e9bd4778ed07bb2f5137",
    },
];

// Called while rendering settings. The downloader already checks SHA-256
// for both sources, so never stream gigabytes of weights on the UI thread.
pub(super) fn complete(dir: &Path) -> bool {
    fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir())
        && fs::symlink_metadata(dir.join("speech_tokenizer")).is_ok_and(|m| m.is_dir())
        && ASSETS.iter().all(|file| {
            fs::symlink_metadata(dir.join(file.path))
                .is_ok_and(|m| m.is_file() && m.len() == file.bytes)
        })
}

pub(super) fn install(dir: &Path, progress: &Shared) -> Result<(), String> {
    if progress.cancel_requested() {
        return Err(tr("下载已取消。").into());
    }
    if !dir.try_exists().map_err(|e| e.to_string())? {
        fs::create_dir(dir).map_err(|e| e.to_string())?;
    }
    if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir())
        || fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .next()
            .is_some()
    {
        return Err(tr("组件压缩包路径无效").into());
    }
    fs::create_dir(dir.join("speech_tokenizer")).map_err(|e| e.to_string())?;
    fetch(progress, |url, file| {
        download_component_file(url, &dir.join(file.path), file.sha256, file.bytes, progress)
    })?;
    if !complete(dir) {
        return Err(tr("组件下载大小无效").into());
    }
    Ok(())
}

fn fetch(
    progress: &Shared,
    mut get: impl FnMut(&str, &Asset) -> Result<(), String>,
) -> Result<(), String> {
    let mut sources = [
        format!("https://www.modelscope.cn/models/{MODEL}/resolve/{MODELSCOPE_REVISION}"),
        format!("https://huggingface.co/{MODEL}/resolve/{REVISION}"),
    ];
    for file in ASSETS {
        let url = |source: &str| format!("{source}/{}", file.path);
        if let Err(first) = get(&url(&sources[0]), file) {
            if progress.cancel_requested() {
                return Err(first);
            }
            // Keep the working source first for the rest of the installation.
            sources.swap(0, 1);
            get(&url(&sources[0]), file).map_err(|second| format!("{first}\n{second}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sources_pin_the_model_and_speech_tokenizer() {
        let mut files = std::collections::HashMap::new();
        for asset in ASSETS {
            assert!(
                asset.sha256.len() == 64 && asset.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            );
            assert!(asset.path.split('/').all(|part| !part.is_empty()
                && !part.starts_with('.')
                && !part.contains([':', '\\'])));
            assert!(files.insert(asset.path, asset.bytes).is_none());
        }
        assert_eq!(files.len(), 11);
        assert_eq!(files.values().sum::<u64>(), BYTES);
        assert_eq!(files["model.safetensors"], 3_833_402_552);
        assert_eq!(files["speech_tokenizer/model.safetensors"], 682_293_092);
        for revision in [REVISION, MODELSCOPE_REVISION] {
            assert_eq!(revision.len(), 40);
            assert!(revision.bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn fallback_retries_the_same_asset_then_keeps_the_working_source() {
        let mut attempts = 0;
        fetch(&Shared::default(), |url, file| {
            attempts += 1;
            if attempts == 1 {
                assert!(url.contains(MODELSCOPE_REVISION));
                return Err("offline".into());
            }
            assert!(url.contains(REVISION));
            assert!(url.ends_with(ASSETS[attempts - 2].path));
            assert_eq!(file.sha256, ASSETS[attempts - 2].sha256);
            Ok(())
        })
        .unwrap();
        assert_eq!(attempts, ASSETS.len() + 1);
    }

    #[test]
    fn cancellation_never_switches_to_another_source() {
        let progress = Shared::default();
        let mut attempts = 0;
        let result = fetch(&progress, |_, _| {
            attempts += 1;
            progress.request_cancel();
            Err("cancelled".into())
        });
        assert_eq!(attempts, 1);
        assert_eq!(result, Err("cancelled".into()));
    }
}
