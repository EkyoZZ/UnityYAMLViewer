//! Shared GUI/CLI pipeline with streaming progress, in-place replacement and export.
use super::*;
mod info;
mod preview;
mod tree;
mod ui;
pub(crate) use ui::{add_files, open, show};

fn window_id() -> egui::Id {
    egui::Id::new("clip_batch_optimization")
}

#[derive(Clone, Debug)]
enum SaveMode {
    InPlace,
    Export(PathBuf),
}
use serde::Serialize;
use std::{
    path::Path,
    sync::{Mutex, OnceLock, mpsc},
};

#[derive(Clone, Serialize, Debug)]
struct ClipReport {
    kind: &'static str,
    name: String,
    before_keys: usize,
    after_keys: usize,
    removed_keys: usize,
    max_error: f64,
}

#[derive(Clone, Serialize, Debug)]
struct FileReport {
    source: PathBuf,
    output: Option<PathBuf>,
    status: String,
    error: Option<String>,
    before_bytes: Option<u64>,
    after_bytes: Option<u64>,
    saved_bytes: Option<i64>,
    before_keys: Option<usize>,
    after_keys: Option<usize>,
    removed_keys: Option<usize>,
    clips: Vec<ClipReport>,
}

impl FileReport {
    fn replaced_source(&self) -> Option<&Path> {
        (self.error.is_none()
            && self.status == "optimized"
            && self.output.as_ref() == Some(&self.source))
        .then_some(self.source.as_path())
    }
}

#[derive(Serialize, Debug)]
struct Report {
    schema_version: u32,
    tolerance: f64,
    files: Vec<FileReport>,
}

#[derive(Debug)]
enum Progress {
    Discovering,
    Queued(usize),
    Started {
        index: usize,
        total: usize,
        path: PathBuf,
    },
    Finished {
        index: usize,
        file: Arc<FileReport>,
    },
    WritingReports,
    Complete {
        result: Result<Report, String>,
        elapsed: std::time::Duration,
    },
}

fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("anim") || e.eq_ignore_ascii_case("fbx"))
}

fn collect(inputs: &[PathBuf], recursive: bool, output: &Path) -> Result<Vec<PathBuf>, String> {
    fn visit(
        path: &Path,
        recursive: bool,
        output: &Path,
        files: &mut Vec<PathBuf>,
    ) -> Result<(), String> {
        let info = match fs::symlink_metadata(path) {
            Ok(info) => info,
            Err(_) => {
                files.push(path.to_path_buf());
                return Ok(());
            }
        };
        if info.file_type().is_symlink() {
            return Ok(());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if info.file_attributes() & 0x400 != 0 {
                return Ok(());
            }
        }
        if info.is_dir() {
            if fs::canonicalize(path).ok().as_ref() == Some(&output.to_path_buf()) {
                return Ok(());
            }
            let mut children = fs::read_dir(path)
                .map_err(|e| e.to_string())?
                .map(|e| e.map(|e| e.path()))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            children.sort_by_cached_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
            for child in children {
                if child.is_file() && supported(&child) || recursive && child.is_dir() {
                    visit(&child, recursive, output, files)?;
                }
            }
        } else if supported(path) {
            files.push(fs::canonicalize(path).map_err(|e| e.to_string())?);
        } else {
            files.push(path.to_path_buf());
        }
        Ok(())
    }
    let mut files = Vec::new();
    let mut roots = inputs.to_vec();
    roots.sort_by_cached_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
    for input in &roots {
        visit(input, recursive, output, &mut files)?;
    }
    let mut seen = std::collections::HashSet::new();
    files.retain(|path| seen.insert(path.clone()));
    if files.is_empty() {
        return Err("No .anim or .fbx inputs found".into());
    }
    Ok(files)
}

fn load_fbx(bytes: &[u8]) -> Result<ufbx::SceneRoot, String> {
    let mut opts = fbx_preview_options();
    opts.retain_dom = true;
    ufbx::load_memory(bytes, opts).map_err(|e| format!("FBX import failed: {e:?}"))
}

fn stack_keys(stack: &ufbx::AnimStack, range: Option<(f64, f64)>) -> usize {
    let mut seen = std::collections::HashSet::new();
    stack
        .layers
        .iter()
        .flat_map(|l| l.anim_props.iter())
        .filter(|p| p.element.type_ == ufbx::ElementType::Node)
        .flat_map(|p| p.anim_value.curves.iter().flatten())
        .filter(|c| seen.insert(c.element.element_id))
        .map(|c| {
            c.keyframes
                .iter()
                .filter(|k| range.is_none_or(|(a, b)| k.time >= a && k.time <= b))
                .count()
        })
        .sum()
}

fn optimize_anim(source: &[u8], tolerance: f64) -> Result<(Vec<u8>, Vec<ClipReport>), String> {
    let text =
        std::str::from_utf8(source).map_err(|e| format!("Expected UTF-8 Unity YAML: {e}"))?;
    let docs = parse_unity_yaml(text);
    let mut output = text.to_owned();
    let mut reports = Vec::new();
    for doc in docs.iter().filter(|d| d.type_name == "AnimationClip").rev() {
        let (draft, before, after, error) =
            animation_curves::optimize_linear_clip(&doc.text, tolerance);
        let range = doc.start_offset..doc.start_offset + doc.text.len();
        if text.get(range.clone()) != Some(doc.text.as_ref()) {
            return Err("Invalid YAML object offset".into());
        }
        output.replace_range(range, &draft);
        let name = doc
            .text
            .lines()
            .find_map(|line| line.strip_prefix("  m_Name:"))
            .unwrap_or("")
            .trim();
        reports.push(ClipReport {
            kind: "clip",
            name: format!("{} ({})", name, doc.file_id),
            before_keys: before,
            after_keys: after,
            removed_keys: before.saturating_sub(after),
            max_error: error,
        });
    }
    if reports.is_empty() {
        return Err("No AnimationClip in YAML".into());
    }
    let candidate = parse_unity_yaml(&output);
    if !candidate
        .iter()
        .map(|d| (&d.file_id, &d.type_name))
        .eq(docs.iter().map(|d| (&d.file_id, &d.type_name)))
    {
        return Err("YAML object identity validation failed".into());
    }
    reports.reverse();
    Ok((output.into_bytes(), reports))
}

fn split_clip_fields(meta_text: &str) -> Vec<Vec<&str>> {
    let mut fields = Vec::new();
    let mut in_clips = false;
    let mut split_clips = Vec::new();
    for line in meta_text.lines() {
        if line == "    clipAnimations:" {
            in_clips = true;
            continue;
        }
        if !in_clips {
            continue;
        }
        if line.starts_with("    - ") {
            if !fields.is_empty() {
                split_clips.push(std::mem::take(&mut fields));
            }
            fields.push(line.trim_start().trim_start_matches("- "));
        } else if line.starts_with("      ") {
            fields.push(line.trim());
        } else if !line.trim().is_empty() {
            break;
        }
    }
    if !fields.is_empty() {
        split_clips.push(fields);
    }
    split_clips
}

fn optimize_fbx(
    source: &[u8],
    meta: Option<&[u8]>,
    tolerance: f64,
) -> Result<(Vec<u8>, Vec<ClipReport>), String> {
    let original = load_fbx(source)?;
    if original.anim_stacks.is_empty() {
        return Err("FBX has no animation takes".into());
    }
    let meta_text = meta
        .map(std::str::from_utf8)
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or("");
    let scale = crate::model_preview::importer_scale(meta_text, original.settings.unit_meters)?;
    let mut bytes = source.to_vec();
    let mut reports = Vec::new();
    for index in 0..original.anim_stacks.len() {
        let scene = load_fbx(&bytes)?;
        let stack = &scene.anim_stacks[index];
        let result = fbx_write::optimize(
            &bytes,
            &scene,
            stack,
            (stack.time_begin, stack.time_end),
            scale,
            tolerance,
        )?;
        let candidate = load_fbx(&result.bytes)?;
        fbx_write::verify(
            &scene,
            &candidate,
            &candidate.anim_stacks[index],
            result.after,
        )?;
        reports.push(ClipReport {
            kind: "take",
            name: stack.element.name.to_string(),
            before_keys: result.before,
            after_keys: result.after,
            removed_keys: result.before.saturating_sub(result.after),
            max_error: result.error,
        });
        bytes = result.bytes;
    }
    // Unity can split a take into several imported Clips. These are range statistics,
    // not additive file totals; the take rows above count each curve once per take.
    let candidate = load_fbx(&bytes)?;
    for fields in split_clip_fields(meta_text) {
        let take = clip_field(&fields, "takeName")
            .ok_or("Split Clip missing takeName")?
            .trim_matches(['\'', '"']);
        let a: f64 = clip_field(&fields, "firstFrame")
            .ok_or("Split Clip missing firstFrame")?
            .parse()
            .map_err(|_| "Invalid firstFrame")?;
        let b: f64 = clip_field(&fields, "lastFrame")
            .ok_or("Split Clip missing lastFrame")?
            .parse()
            .map_err(|_| "Invalid lastFrame")?;
        if !a.is_finite() || !b.is_finite() || a > b || original.settings.frames_per_second <= 0.0 {
            return Err("Invalid split Clip range".into());
        }
        let stack = find_fbx_stack(&original, take)?;
        let range = fbx_time_range(stack, Some((a, b)), original.settings.frames_per_second);
        let before = stack_keys(stack, Some(range));
        let after = stack_keys(find_fbx_stack(&candidate, take)?, Some(range));
        let error = reports
            .iter()
            .find(|r| r.name == take)
            .map_or(0.0, |r| r.max_error);
        reports.push(ClipReport {
            kind: "split_clip",
            name: format!(
                "Clip: {} [{}]",
                clip_field(&fields, "name").unwrap_or(take),
                take
            ),
            before_keys: before,
            after_keys: after,
            removed_keys: before.saturating_sub(after),
            max_error: error,
        });
    }
    Ok((bytes, reports))
}

fn default_report_directory() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(format!(
            "clipopt-report-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ))
}

fn csv_cell(value: impl std::fmt::Display) -> String {
    format!("\"{}\"", value.to_string().replace('"', "\"\""))
}

fn verify_source(path: &Path, source: &[u8], meta: Option<&[u8]>) -> Result<(), String> {
    if fs::read(path).map_err(|e| e.to_string())? != source
        || read_optional_fbx_meta(&path.with_added_extension("meta"))?.as_deref() != meta
    {
        return Err("Source or metadata changed during optimization".into());
    }
    Ok(())
}

#[cfg(test)]
fn run(
    inputs: Vec<PathBuf>,
    output: PathBuf,
    recursive: bool,
    tolerance: f64,
) -> Result<Report, String> {
    run_with_progress(
        inputs,
        output,
        recursive,
        tolerance,
        SaveMode::InPlace,
        |_| {},
    )
}

fn run_with_progress(
    inputs: Vec<PathBuf>,
    output: PathBuf,
    recursive: bool,
    tolerance: f64,
    mode: SaveMode,
    mut progress: impl FnMut(Progress),
) -> Result<Report, String> {
    if !tolerance.is_finite() || !(0.0..=1000.0).contains(&tolerance) {
        return Err("Tolerance must be finite and between 0 and 1000".into());
    }
    // Reports have their own fresh directory; optimized assets replace their sources.
    if output.exists() {
        return Err("Output directory already exists; choose a new directory".into());
    }
    progress(Progress::Discovering);
    let files = collect(&inputs, recursive, &output)?;
    let total = files.len();
    progress(Progress::Queued(total));
    if let SaveMode::Export(directory) = &mode {
        if directory == &output || directory.exists() && !directory.is_dir() {
            return Err("Export destination must be a directory separate from reports".into());
        }
    }
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir(&output).map_err(|e| e.to_string())?;
    let output = fs::canonicalize(&output).map_err(|e| e.to_string())?;
    let mode = match mode {
        SaveMode::InPlace => SaveMode::InPlace,
        SaveMode::Export(path) => {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            let directory = fs::canonicalize(path).map_err(|e| e.to_string())?;
            if directory == output {
                return Err("Export directory must be separate from reports".into());
            }
            SaveMode::Export(directory)
        }
    };
    let mut report = Report {
        schema_version: 1,
        tolerance,
        files: Vec::new(),
    };
    for (offset, path) in files.into_iter().enumerate() {
        progress(Progress::Started {
            index: offset + 1,
            total,
            path: path.clone(),
        });
        let mut row = FileReport {
            source: path.clone(),
            output: None,
            status: "failed".into(),
            error: None,
            before_bytes: None,
            after_bytes: None,
            saved_bytes: None,
            before_keys: None,
            after_keys: None,
            removed_keys: None,
            clips: Vec::new(),
        };
        let result = (|| -> Result<(), String> {
            if !supported(&path) {
                return Err("Only .anim and .fbx inputs are supported".into());
            }
            if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
                return Err("Input exceeds 64 MiB processing budget".into());
            }
            let source = fs::read(&path).map_err(|e| e.to_string())?;
            row.before_bytes = Some(source.len() as u64);
            let is_fbx = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("fbx"));
            let meta = read_optional_fbx_meta(&path.with_added_extension("meta"))?;
            let (bytes, clips) = if is_fbx {
                optimize_fbx(&source, meta.as_deref(), tolerance)?
            } else {
                optimize_anim(&source, tolerance)?
            };
            let (before_keys, after_keys) = if is_fbx {
                let before = load_fbx(&source)?
                    .anim_curves
                    .iter()
                    .map(|c| c.keyframes.len())
                    .sum::<usize>();
                let after = load_fbx(&bytes)?
                    .anim_curves
                    .iter()
                    .map(|c| c.keyframes.len())
                    .sum::<usize>();
                (before, after)
            } else {
                (
                    clips.iter().map(|c| c.before_keys).sum(),
                    clips.iter().map(|c| c.after_keys).sum(),
                )
            };
            let dest = match &mode {
                SaveMode::InPlace => {
                    if bytes != source {
                        replace_fbx_bytes(&path, &source, meta.as_deref(), &bytes)?;
                    } else {
                        verify_source(&path, &source, meta.as_deref())?;
                    }
                    path.clone()
                }
                SaveMode::Export(directory) => {
                    verify_source(&path, &source, meta.as_deref())?;
                    let dest = directory.join(format!(
                        "{:04}_{}",
                        offset + 1,
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    // Validate sidecar UTF-8 before creating any output for this file.
                    let exported_meta = meta
                        .as_deref()
                        .map(|bytes| {
                            std::str::from_utf8(bytes).map(|text| {
                                text.split_inclusive('\n')
                                    .filter(|line| {
                                        !line.trim_start_matches('\u{feff}').starts_with("guid:")
                                    })
                                    .collect::<String>()
                            })
                        })
                        .transpose()
                        .map_err(|e| e.to_string())?;
                    save_new_animation(&dest, &bytes)?;
                    let saved = fs::read(&dest).map_err(|e| e.to_string());
                    if !saved.is_ok_and(|saved| saved == bytes) {
                        let _ = fs::remove_file(&dest);
                        return Err("Export readback verification failed".into());
                    }
                    if let Some(text) = exported_meta
                        && let Err(error) =
                            save_new_animation(&dest.with_added_extension("meta"), text.as_bytes())
                    {
                        let _ = fs::remove_file(&dest);
                        return Err(error);
                    }
                    dest
                }
            };
            row.after_bytes = Some(bytes.len() as u64);
            row.saved_bytes = Some(source.len() as i64 - bytes.len() as i64);
            row.before_keys = Some(before_keys);
            row.after_keys = Some(after_keys);
            row.removed_keys = Some(before_keys.saturating_sub(after_keys));
            row.status = if clips.iter().any(|c| c.removed_keys > 0) {
                "optimized"
            } else {
                "unchanged"
            }
            .into();
            row.clips = clips;
            row.output = Some(dest);
            Ok(())
        })();
        if let Err(e) = result {
            row.error = Some(e);
        }
        progress(Progress::Finished {
            index: offset + 1,
            file: Arc::new(row.clone()),
        });
        report.files.push(row);
    }
    progress(Progress::WritingReports);
    let json = serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?;
    save_new_animation(&output.join("report.json"), &json)?;
    let mut csv = String::from(
        "\u{feff}source,output,status,error,kind,clip,before_keys,after_keys,removed_keys,max_error,before_bytes,after_bytes,saved_bytes,file_before_keys,file_after_keys,file_removed_keys\r\n",
    );
    for file in &report.files {
        let rows: Vec<Option<&ClipReport>> = if file.clips.is_empty() {
            vec![None]
        } else {
            file.clips.iter().map(Some).collect()
        };
        for clip in rows {
            let cells = vec![
                file.source.display().to_string(),
                file.output
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
                file.status.clone(),
                file.error.clone().unwrap_or_default(),
                clip.map(|c| c.kind.to_owned()).unwrap_or_default(),
                clip.map(|c| c.name.clone()).unwrap_or_default(),
                clip.map(|c| c.before_keys.to_string()).unwrap_or_default(),
                clip.map(|c| c.after_keys.to_string()).unwrap_or_default(),
                clip.map(|c| c.removed_keys.to_string()).unwrap_or_default(),
                clip.map(|c| c.max_error.to_string()).unwrap_or_default(),
                file.before_bytes.map(|v| v.to_string()).unwrap_or_default(),
                file.after_bytes.map(|v| v.to_string()).unwrap_or_default(),
                file.saved_bytes.map(|v| v.to_string()).unwrap_or_default(),
                file.before_keys.map(|v| v.to_string()).unwrap_or_default(),
                file.after_keys.map(|v| v.to_string()).unwrap_or_default(),
                file.removed_keys.map(|v| v.to_string()).unwrap_or_default(),
            ];
            csv.push_str(
                &cells
                    .into_iter()
                    .map(csv_cell)
                    .collect::<Vec<_>>()
                    .join(","),
            );
            csv.push_str("\r\n");
        }
    }
    save_new_animation(&output.join("report.csv"), csv.as_bytes())?;
    Ok(report)
}

pub(crate) fn dispatch() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next()?.to_str() != Some("clipopt") {
        return None;
    }
    crate::command_line::attach_console();
    let result = cli(args.collect());
    Some(match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("clipopt: {e}");
            2
        }
    })
}

pub(crate) fn help() -> &'static str {
    const DOCUMENT: &str = include_str!("../../docs/command-help/en.md");
    &DOCUMENT[DOCUMENT
        .find("## Batch Clip keyframe optimization")
        .expect("Clip CLI Markdown section")..]
}

fn cli(args: Vec<std::ffi::OsString>) -> Result<i32, String> {
    let mut inputs = Vec::new();
    let mut output = None;
    let mut tolerance = 0.001;
    let mut recursive = false;
    let mut export = None;
    let mut explicit_in_place = false;
    let mut args = args.into_iter();
    let mut positional = false;
    while let Some(arg) = args.next() {
        match if positional { None } else { arg.to_str() } {
            Some("--help" | "-h") => {
                println!("{}", help());
                return Ok(0);
            }
            Some("--output" | "--report-dir") => {
                if output.is_some() {
                    return Err("Duplicate --output".into());
                }
                output = Some(PathBuf::from(args.next().ok_or("Missing --output value")?));
            }
            Some("--tolerance") => {
                tolerance = args
                    .next()
                    .ok_or("Missing --tolerance value")?
                    .to_str()
                    .ok_or("Invalid tolerance")?
                    .parse::<f64>()
                    .map_err(|_| "Invalid tolerance")?
            }
            Some("--recursive") => recursive = true,
            Some("--in-place") => explicit_in_place = true,
            Some("--export-dir") => {
                if export.is_some() {
                    return Err("Duplicate --export-dir".into());
                }
                export = Some(PathBuf::from(
                    args.next().ok_or("Missing --export-dir value")?,
                ));
            }
            Some("--") => positional = true,
            Some(s) if s.starts_with('-') => return Err(format!("Unknown option: {s}")),
            _ => inputs.push(PathBuf::from(arg)),
        }
    }
    if inputs.is_empty() {
        return Err("Supply a directory, a file or multiple files; use clipopt --help".into());
    }
    if explicit_in_place && export.is_some() {
        return Err("--in-place conflicts with --export-dir".into());
    }
    let report = run_with_progress(
        inputs,
        output.unwrap_or_else(default_report_directory),
        recursive,
        tolerance,
        export.map_or(SaveMode::InPlace, SaveMode::Export),
        |_| {},
    )?;
    let failed = report.files.iter().filter(|f| f.error.is_some()).count();
    println!(
        "Processed {} files; {failed} failed. Reports saved.",
        report.files.len()
    );
    Ok(if failed == 0 { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) struct Temp(pub(super) PathBuf);
    impl Temp {
        pub(super) fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "uyv-clip-batch-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    pub(super) fn clip(id: usize) -> String {
        format!(
            "--- !u!74 &{id}\nAnimationClip:\n  m_Name: Move{id}\n  m_FloatCurves:\n  - curve:\n      m_Curve:\n      - serializedVersion: 3\n        time: 0\n        value: 1\n      - serializedVersion: 3\n        time: 1\n        value: 2\n      - serializedVersion: 3\n        time: 2\n        value: 3\n    attribute: m_LocalPosition.x\n    path: Child\n    classID: 4\n  m_StopTime: 2\n"
        )
    }
    #[test]
    fn multiple_anim_objects_preserve_bom_crlf_and_other_objects() {
        let source = format!(
            "\u{feff}%YAML 1.1\n{}--- !u!1 &1\nGameObject:\n  m_Name: Unchanged\n{}",
            clip(74),
            clip(75)
        )
        .replace('\n', "\r\n");
        let (bytes, reports) = optimize_anim(source.as_bytes(), 0.001).unwrap();
        assert!(bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert_eq!(reports.len(), 2);
        assert!(
            reports
                .iter()
                .all(|r| r.before_keys == 3 && r.after_keys == 2 && r.removed_keys == 1)
        );
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.contains("GameObject:\r\n  m_Name: Unchanged\r\n"));
        assert_eq!(
            text.bytes().filter(|b| *b == b'\n').count(),
            text.matches("\r\n").count()
        );
    }
    #[test]
    fn batch_replaces_in_place_deduplicates_and_reports_failures() {
        let temp = Temp::new();
        let a = temp.0.join("a");
        let b = temp.0.join("b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        let first = a.join("move.anim");
        let second = b.join("move.anim");
        let source = clip(74);
        fs::write(&first, &source).unwrap();
        fs::write(&second, &source).unwrap();
        let invalid = a.join("bad.FBX");
        fs::write(&invalid, b"not fbx").unwrap();
        let missing = temp.0.join("missing.anim");
        let out = temp.0.join("results");
        let report = run(
            vec![a.clone(), first.clone(), second.clone(), missing],
            out.clone(),
            false,
            0.001,
        )
        .unwrap();
        assert_eq!(report.files.len(), 4);
        assert_eq!(
            report.files.iter().filter(|r| r.status == "failed").count(),
            2
        );
        let good: Vec<_> = report
            .files
            .iter()
            .filter(|r| r.status == "optimized")
            .collect();
        assert_eq!(good.len(), 2);
        assert_ne!(good[0].output, good[1].output);
        for row in good {
            assert_eq!(row.replaced_source(), Some(row.source.as_path()));
            assert_eq!(row.removed_keys, Some(1));
            let size = fs::metadata(row.output.as_ref().unwrap()).unwrap().len();
            assert_eq!(row.after_bytes, Some(size));
            assert_eq!(row.saved_bytes, Some(source.len() as i64 - size as i64));
        }
        assert_ne!(fs::read_to_string(first).unwrap(), source);
        assert_ne!(fs::read_to_string(second).unwrap(), source);
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(json["files"].as_array().unwrap().len(), 4);
        assert!(
            fs::read(out.join("report.csv"))
                .unwrap()
                .starts_with(&[0xef, 0xbb, 0xbf])
        );
        assert!(
            run(vec![a], out, false, 0.001)
                .unwrap_err()
                .contains("already exists")
        );
    }
    #[test]
    fn export_and_streaming_events_preserve_source_and_report_incrementally() {
        let temp = Temp::new();
        let folder = temp.0.join("z_folder");
        fs::create_dir(&folder).unwrap();
        let nested = folder.join("file.anim");
        let loose = temp.0.join("a_loose.anim");
        let source = clip(74);
        let meta = "fileFormatVersion: 2\nguid: source-guid\n";
        for p in [&nested, &loose] {
            fs::write(p, &source).unwrap();
            fs::write(p.with_added_extension("meta"), meta).unwrap();
        }
        let output = temp.0.join("exports");
        fs::create_dir(&output).unwrap();
        let reports = temp.0.join("reports");
        let mut events = Vec::new();
        let report = run_with_progress(
            vec![loose.clone(), folder.clone(), nested.clone()],
            reports.clone(),
            false,
            0.001,
            SaveMode::Export(output.clone()),
            |event| match &event {
                Progress::Finished { index, file } => {
                    assert_eq!(file.removed_keys, Some(1));
                    assert!(
                        !reports.join("report.json").exists(),
                        "Per-file events must arrive before reports are written"
                    );
                    assert!(file.output.as_ref().unwrap().exists());
                    events.push(format!("finished:{index}"));
                }
                Progress::Started { index, path, .. } => {
                    if *index == 1 {
                        assert_eq!(path, &fs::canonicalize(&nested).unwrap());
                    }
                    events.push(format!("started:{index}"));
                }
                Progress::Queued(total) => {
                    assert_eq!(*total, 2);
                    events.push("queued".into());
                }
                Progress::Discovering => events.push("discovering".into()),
                Progress::WritingReports => events.push("reporting".into()),
                _ => (),
            },
        )
        .unwrap();
        assert_eq!(
            events,
            [
                "discovering",
                "queued",
                "started:1",
                "finished:1",
                "started:2",
                "finished:2",
                "reporting"
            ]
        );
        for p in [&nested, &loose] {
            assert_eq!(fs::read_to_string(p).unwrap(), source);
            assert_eq!(
                fs::read_to_string(p.with_added_extension("meta")).unwrap(),
                meta
            );
        }
        assert_eq!(report.files.len(), 2);
        for row in &report.files {
            let path = row.output.as_ref().unwrap();
            assert!(
                row.replaced_source().is_none(),
                "Export must not trigger source reload notifications"
            );
            assert_ne!(path, &row.source);
            assert!(
                !fs::read_to_string(path.with_added_extension("meta"))
                    .unwrap()
                    .contains("guid:")
            );
            assert_eq!(row.after_bytes, Some(fs::metadata(path).unwrap().len()));
        }
        let protected = fs::read(report.files[0].output.as_ref().unwrap()).unwrap();
        let again = run_with_progress(
            vec![folder, loose],
            temp.0.join("again"),
            false,
            0.001,
            SaveMode::Export(output),
            |_| {},
        )
        .unwrap();
        assert!(again.files.iter().all(|file| file.status == "failed"));
        assert_eq!(
            fs::read(report.files[0].output.as_ref().unwrap()).unwrap(),
            protected
        );
    }
    #[test]
    fn replacement_preserves_metadata_and_refuses_external_changes() {
        let temp = Temp::new();
        let path = temp.0.join("move.anim");
        let source = clip(74);
        let meta = b"fileFormatVersion: 2\nguid: original-guid\n";
        fs::write(&path, &source).unwrap();
        fs::write(path.with_added_extension("meta"), meta).unwrap();
        let report = run(vec![path.clone()], temp.0.join("reports"), false, 0.001).unwrap();
        assert_eq!(report.files[0].status, "optimized");
        assert_eq!(
            report.files[0].source,
            report.files[0].output.clone().unwrap()
        );
        assert_eq!(fs::read(path.with_added_extension("meta")).unwrap(), meta);
        let optimized = fs::read(&path).unwrap();
        assert!(replace_fbx_bytes(&path, source.as_bytes(), Some(meta), b"stale").is_err());
        assert_eq!(fs::read(&path).unwrap(), optimized);
        fs::write(path.with_added_extension("meta"), b"external edit").unwrap();
        assert!(replace_fbx_bytes(&path, &optimized, Some(meta), b"stale").is_err());
        assert_eq!(fs::read(&path).unwrap(), optimized);
        let unchanged = run(vec![path.clone()], temp.0.join("again"), false, 0.001).unwrap();
        assert_eq!(unchanged.files[0].status, "unchanged");
        assert_eq!(
            fs::read(path.with_added_extension("meta")).unwrap(),
            b"external edit"
        );
        assert_eq!(fs::read(&path).unwrap(), optimized);
    }
    #[test]
    fn discovery_is_recursive_only_when_requested_and_cli_rejects_invalid_arguments() {
        let temp = Temp::new();
        let input = temp.0.join("input");
        let nested = input.join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(input.join("a.anim"), clip(74)).unwrap();
        fs::write(nested.join("b.ANIM"), clip(75)).unwrap();
        let out = temp.0.join("output");
        assert_eq!(collect(&[input.clone()], false, &out).unwrap().len(), 1);
        assert_eq!(collect(&[input.clone()], true, &out).unwrap().len(), 2);
        for args in [
            vec!["--output"],
            vec!["--unknown"],
            vec!["--output", "x"],
            vec!["a.anim", "--tolerance", "NaN", "--output", "x"],
        ] {
            assert!(cli(args.into_iter().map(Into::into).collect()).is_err());
        }
        for tolerance in [f64::NAN, f64::INFINITY, -1.0, 1001.0] {
            assert!(run(vec![input.clone()], out.clone(), false, tolerance).is_err());
            assert!(!out.exists());
        }
        assert_eq!(csv_cell("a,\"b\"\nc"), "\"a,\"\"b\"\"\nc\"");
    }
    #[test]
    #[ignore = "Requires the local g001 FBX fixture; does not modify the fixture"]
    fn binary_fbx_batch_replaces_copies_and_preserves_metadata() {
        let path = PathBuf::from(
            "C:/Git/g001_client_new/Assets/Res/Role/AllNewAnim/AnimChildren/children@listen.FBX",
        );
        let source = fs::read(&path).unwrap();
        let meta = fs::read(path.with_added_extension("meta")).unwrap();
        let temp = Temp::new();
        let a = temp.0.join("a.fbx");
        let b = temp.0.join("b.fbx");
        for p in [&a, &b] {
            fs::write(p, &source).unwrap();
            fs::write(p.with_added_extension("meta"), &meta).unwrap();
        }
        let report = run(vec![a.clone(), b], temp.0.join("out"), false, 0.001).unwrap();
        assert_eq!(report.files.len(), 2);
        for row in &report.files {
            assert!(row.error.is_none(), "{:?}", row.error);
            assert!(row.removed_keys.unwrap() > 0);
            assert!(row.clips.iter().any(|c| c.kind == "take"));
            let out = row.output.as_ref().unwrap();
            let text = fs::read_to_string(out.with_added_extension("meta")).unwrap();
            assert_eq!(text.as_bytes(), meta.as_slice());
            assert!(load_fbx(&fs::read(out).unwrap()).is_ok());
        }
        assert_ne!(fs::read(a).unwrap(), source);
        assert_eq!(fs::read(&path).unwrap(), source);
        assert_eq!(fs::read(path.with_added_extension("meta")).unwrap(), meta);
    }
}
