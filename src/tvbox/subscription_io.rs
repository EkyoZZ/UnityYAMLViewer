//! Portable snapshots. Never extract paths supplied by an archive.
use super::*;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};
use subscriptions::Subscription;

const FILES: [&str; 2] = ["index.cjs", "index.config.cjs"];
const JS_LIMIT: u64 = 16 * 1024 * 1024;
const JSON_LIMIT: u64 = 8 * 1024 * 1024;
const INVALID: &str = "订阅文件无效或不完整";
const MISSING: &str = "没有可导出的订阅缓存";
fn invalid() -> String {
    tr(INVALID).to_owned()
}
fn limited(input: impl Read, limit: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    input
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err(tr("响应文件过大").into());
    }
    if bytes.is_empty() {
        return Err(invalid());
    }
    Ok(bytes)
}
fn read_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    limited(fs::File::open(path).map_err(|e| e.to_string())?, limit)
}
fn cached_pair(root: &Path) -> Result<[Vec<u8>; 2], String> {
    let bytes =
        read_file(&root.join("current.json"), 1024 * 1024).map_err(|_| tr(MISSING).to_owned())?;
    let record: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    let generation = record["generation"]
        .as_str()
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(invalid)?;
    let read = |name: &str| {
        let data = read_file(&root.join(generation).join(name), JS_LIMIT)?;
        if record["hashes"][name] != format!("{:x}", Sha256::digest(&data)) {
            return Err(invalid());
        }
        Ok(data)
    };
    Ok([read(FILES[0])?, read(FILES[1])?])
}
fn pack(pair: [Vec<u8>; 2]) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in FILES.into_iter().zip(pair) {
        zip.start_file(
            name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored),
        )
        .map_err(|e| e.to_string())?;
        zip.write_all(&data).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}
fn unpack(bytes: &[u8]) -> Result<[Vec<u8>; 2], String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| invalid())?;
    if zip.len() != 2 {
        return Err(invalid());
    }
    let mut pair = [Vec::new(), Vec::new()];
    for (slot, name) in pair.iter_mut().zip(FILES) {
        let file = zip.by_name(name).map_err(|_| invalid())?;
        if !file.is_file() || file.is_symlink() || file.size() > JS_LIMIT {
            return Err(invalid());
        }
        *slot = limited(file, JS_LIMIT)?;
    }
    Ok(pair)
}
fn cms_json(source: &Subscription, sites: &[Site]) -> Result<Vec<u8>, String> {
    let first = sites.first().ok_or_else(|| tr(MISSING).to_owned())?;
    let prefix = source.key("");
    let entries:Vec<_>=sites.iter().map(|s|{
        let mut headers=serde_json::Map::new();
        if let Some(map)=s.ext["headers"].as_object(){
            for (k,v) in map{
                if matches!(k.to_ascii_lowercase().as_str(),"user-agent"|"referer"|"origin"|"accept"|"accept-language"){
                    headers.insert(k.clone(),v.clone());
                }
            }
        }
        json!({"key":s.key.strip_prefix(&prefix).unwrap_or(&s.key),"type":"cms","name":s.name,"api":s.api,
            "enabled":s.enabled,"searchable":s.searchable,"header":headers,
            "playUrl":s.parsing["playUrl"],"click":s.parsing["click"]})
    }).collect();
    let mut parses = first.parsing["parses"].clone();
    if let Some(list) = parses.as_array_mut() {
        for item in list {
            if let Some(map) = item.as_object_mut() {
                map.retain(|k, _| matches!(k.as_str(), "name" | "url" | "type" | "flags"));
            }
        }
    }
    let bytes = serde_json::to_vec_pretty(
        &json!({"sites":entries,"parses":parses,"flags":first.parsing["flags"]}),
    )
    .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > JSON_LIMIT {
        return Err(tr("响应文件过大").into());
    }
    Ok(bytes)
}
fn confirm(title: &str, message: &str) -> bool {
    rfd::MessageDialog::new()
        .set_title(tr(title))
        .set_description(tr(message))
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .show()
        == rfd::MessageDialogResult::Ok
}
fn install(files: &[(&str, &[u8])]) -> Result<PathBuf, String> {
    let parent = crate::third_party::component_root()?.join("utvbox-imports");
    fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let dir = parent.join(Subscription::blank().id);
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    for (name, data) in files {
        if let Err(e) = fs::write(dir.join(name), data) {
            for (file, _) in files {
                let _ = fs::remove_file(dir.join(file));
            }
            let _ = fs::remove_dir(&dir);
            return Err(e.to_string());
        }
    }
    Ok(dir.join(files[0].0))
}
pub(super) fn import(path: &Path, source: &mut Subscription) -> Result<bool, String> {
    let file = if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("zip"))
    {
        if source.kind == "cms" {
            return Err(invalid());
        }
        if !confirm(
            "导入订阅",
            "CatPaw JS 会在本机执行脚本。仅导入可信来源的 ZIP。继续吗？",
        ) {
            return Ok(false);
        }
        let data = read_file(path, JS_LIMIT * 2 + 1024 * 1024)?;
        let pair = unpack(&data)?;
        install(&[(FILES[0], &pair[0]), (FILES[1], &pair[1])])?
    } else if source.kind == "cms" {
        let data = read_file(path, JSON_LIMIT)?;
        let value: Value = serde_json::from_str(
            std::str::from_utf8(&data)
                .map_err(|_| invalid())?
                .trim_start_matches('\u{feff}'),
        )
        .map_err(|_| invalid())?;
        let root = if value.get("sites").is_some() {
            &value
        } else {
            &value["data"]
        };
        if !root["sites"].is_array() {
            return Err(invalid());
        }
        let mut local = source.clone();
        local.source.clear();
        cms::from_config(&local, root)?;
        install(&[("sites.json", &data)])?
    } else {
        path.to_owned()
    };
    if source.name.trim().is_empty() {
        source.name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
    }
    source.source = file.to_string_lossy().into_owned();
    Ok(true)
}
pub(super) fn export(
    project: &Path,
    source: &Subscription,
    cache: &HashMap<String, Vec<stations::CachedSite>>,
) -> Result<(), String> {
    let (ext, bytes) = if source.kind == "cms" {
        let sites = cache
            .get(&subscriptions::cache_key(source))
            .map(|v| stations::restore_cms(v))
            .unwrap_or_default();
        ("json", cms_json(source, &sites)?)
    } else {
        let root = runtime::Service::cache_root(
            &source.source,
            project,
            if source.legacy { "" } else { &source.id },
        )?;
        ("zip", pack(cached_pair(&root)?)?)
    };
    if !confirm(
        "导出订阅",
        "订阅脚本或地址可能含有密钥。分享前请检查文件内容。继续导出吗？",
    ) {
        return Ok(());
    }
    let name: String = source
        .name
        .trim()
        .chars()
        .take(80)
        .map(|c| {
            if c.is_control() || r#"\/:*?"<>|"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let name = name.trim_matches([' ', '.']);
    let name = if name.is_empty() {
        source.kind.as_str()
    } else {
        name
    };
    let Some(dest) = rfd::FileDialog::new()
        .add_filter(ext, &[ext])
        .set_file_name(format!("{name}.{ext}"))
        .save_file()
    else {
        return Ok(());
    };
    if !dest
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(ext))
    {
        return Err(invalid());
    }
    let tmp = dest.with_file_name(format!(".{}.tmp", Subscription::blank().id));
    let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    let result = file
        .write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string());
    drop(file);
    let result = result.and_then(|_| crate::playlist::replace(&tmp, &dest));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catpaw_roundtrip_preserves_exact_bytes_and_rejects_corruption() {
        let pair = [
            b"module.exports={start(){}}".to_vec(),
            b"module.exports={}".to_vec(),
        ];
        let mut bytes = pack(pair.clone()).unwrap();
        assert_eq!(unpack(&bytes).unwrap(), pair);
        let index = bytes
            .windows(pair[0].len())
            .position(|w| w == pair[0])
            .unwrap();
        bytes[index] ^= 1;
        assert!(unpack(&bytes).is_err());
        assert!(unpack(&bytes[..10]).is_err());
        assert!(limited(&b"abc"[..], 2).is_err());
    }

    #[test]
    fn reject_incomplete_extra_and_traversal_entries() {
        for names in [
            vec![FILES[0]],
            vec![FILES[0], "../index.config.cjs"],
            vec![FILES[0], FILES[1], "history.json"],
        ] {
            let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
            for name in names {
                zip.start_file(name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(b"test").unwrap();
            }
            assert!(unpack(&zip.finish().unwrap().into_inner()).is_err());
        }
    }

    #[test]
    fn cms_roundtrip_rekeys_and_filters_headers() {
        let mut old = Subscription::blank();
        old.kind = "cms".into();
        let config = json!({"sites":[{"key":"one","name":"测试","type":"cms","api":"https://example.invalid/vod","searchable":false,"header":{"Cookie":"secret","Authorization":"secret","User-Agent":"test"}}]});
        let (sites, _) = cms::from_config(&old, &config).unwrap();
        let snapshot = stations::snapshot(&sites, "");
        let bytes = cms_json(&old, &stations::restore_cms(&snapshot)).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("secret"));
        let new = Subscription::blank();
        let (restored, _) =
            cms::from_config(&new, &serde_json::from_slice(&bytes).unwrap()).unwrap();
        assert_eq!(restored[0].key, new.key("one"));
        assert_eq!(restored[0].ext["headers"]["User-Agent"], "test");
        assert!(!restored[0].searchable);
        assert_eq!(restored[0].api, sites[0].api);
        assert!(cms_json(&new, &[]).is_err());
    }
}
