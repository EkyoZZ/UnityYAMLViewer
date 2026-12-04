use super::*;
use crate::localization::tr;

pub(super) struct Node {
    pub path: PathBuf,
    directory: bool,
    children: Option<Vec<Node>>,
    pending: Option<mpsc::Receiver<Result<Vec<Node>, String>>>,
    error: Option<String>,
}

impl Node {
    fn new(path: PathBuf, directory: bool) -> Self {
        Self {
            path,
            directory,
            children: None,
            pending: None,
            error: None,
        }
    }

    pub fn refresh(&mut self) {
        self.children = None;
        self.pending = None;
        self.error = None;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, view: &mut View<'_>, root: bool) {
        let name = self
            .path
            .file_name()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy();
        if !self.directory {
            let info = view.info.request(&self.path).cloned();
            if info.is_none() {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            let current = view.current == Some(self.path.as_path());
            let selected = view.selected.as_deref() == Some(self.path.as_path());
            let status = view.statuses.get(&self.path).map(String::as_str);
            let (prefix, color) = if current {
                (tr("处理中"), ui.visuals().warn_fg_color)
            } else {
                match status {
                    Some("optimized") => (tr("已优化"), egui::Color32::from_rgb(100, 190, 130)),
                    Some("unchanged") => (tr("无变化"), ui.visuals().weak_text_color()),
                    Some("failed") => (tr("失败"), ui.visuals().error_fg_color),
                    _ => ("", ui.visuals().text_color()),
                }
            };
            let title = if prefix.is_empty() {
                name.into_owned()
            } else {
                format!("[{prefix}] {name}")
            };
            let details = match &info {
                Some(info) => format!(
                    "{} · {}",
                    info.keys
                        .map_or_else(|| "—".into(), |keys| keys.to_string()),
                    info.bytes
                        .map_or_else(|| "—".into(), crate::app_cache::format_size)
                ),
                None => tr("正在读取文件信息…").to_owned(),
            };
            let no_timeline = view.no_timeline.contains(&self.path)
                || info.as_ref().is_some_and(|info| info.keys == Some(0));
            let color = if no_timeline && !current && status != Some("failed") {
                ui.visuals().weak_text_color()
            } else {
                color
            };
            let mut text = egui::text::LayoutJob::default();
            let font = egui::TextStyle::Button.resolve(ui.style());
            let format = |color| egui::TextFormat {
                font_id: font.clone(),
                color,
                ..Default::default()
            };
            text.append(&title, 0.0, format(color));
            let muted = ui.visuals().weak_text_color();
            text.append(" (", 0.0, format(muted));
            if let Some(info) = &info {
                let (blue, green) = if ui.visuals().dark_mode {
                    (
                        egui::Color32::from_rgb(100, 170, 245),
                        egui::Color32::from_rgb(100, 190, 130),
                    )
                } else {
                    (
                        egui::Color32::from_rgb(25, 95, 190),
                        egui::Color32::from_rgb(25, 130, 65),
                    )
                };
                text.append(
                    &info
                        .keys
                        .map_or_else(|| "—".into(), |keys| keys.to_string()),
                    0.0,
                    format(blue),
                );
                text.append(" · ", 0.0, format(muted));
                text.append(
                    &info
                        .bytes
                        .map_or_else(|| "—".into(), crate::app_cache::format_size),
                    0.0,
                    format(green),
                );
            } else {
                text.append(&details, 0.0, format(muted));
            }
            text.append(")", 0.0, format(muted));
            let response = ui
                .add(
                    egui::Button::new(text)
                        .selected(selected || current)
                        .frame(false)
                        .truncate(),
                )
                .on_hover_text(
                    if let Some(error) = info.as_ref().and_then(|info| info.error.as_ref()) {
                        format!("{}\n{}\n{}", self.path.display(), details, error)
                    } else if no_timeline {
                        format!(
                            "{}\n{}\n{}",
                            self.path.display(),
                            details,
                            tr("没有可预览的时间轴")
                        )
                    } else {
                        format!("{}\n{}", self.path.display(), details)
                    },
                );
            if response.clicked() {
                *view.selected = Some(self.path.clone());
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
            if *view.reveal_pending && view.reveal == Some(self.path.as_path()) {
                response.scroll_to_me(Some(egui::Align::Center));
                *view.reveal_pending = false;
            }
            return;
        }
        let locate = *view.reveal_pending && view.reveal.is_some_and(|p| p.starts_with(&self.path));
        let title = egui::RichText::new(name.as_ref()).strong();
        egui::CollapsingHeader::new(title)
            .id_salt(("clip_batch_tree", &self.path))
            .default_open(root)
            .open(locate.then_some(true))
            .show(ui, |ui| {
                if let Some(rx) = &self.pending {
                    match rx.try_recv() {
                        Ok(result) => {
                            self.pending = None;
                            match result {
                                Ok(nodes) => self.children = Some(nodes),
                                Err(e) => self.error = Some(e),
                            }
                        }
                        Err(mpsc::TryRecvError::Disconnected) => {
                            self.pending = None;
                            self.error = Some(tr("目录扫描失败").into());
                        }
                        Err(mpsc::TryRecvError::Empty) => (),
                    }
                }
                if self.children.is_none() && self.pending.is_none() && self.error.is_none() {
                    let path = self.path.clone();
                    let ctx = ui.ctx().clone();
                    let viewport = ctx.viewport_id();
                    let (tx, rx) = mpsc::channel();
                    self.pending = Some(rx);
                    std::thread::spawn(move || {
                        let _ = tx.send(read_directory(&path));
                        ctx.request_repaint_of(viewport);
                        ctx.request_repaint_of(egui::ViewportId::ROOT);
                    });
                }
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, tr("目录扫描失败"))
                        .on_hover_text(error);
                } else if let Some(children) = &mut self.children {
                    if children.is_empty() {
                        ui.weak(tr("空目录"));
                    }
                    for child in children {
                        child.show(ui, view, false);
                    }
                } else {
                    ui.spinner();
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(100));
                }
            })
            .header_response
            .on_hover_text(self.path.display().to_string());
    }
}

pub(super) struct View<'a> {
    pub current: Option<&'a Path>,
    pub selected: &'a mut Option<PathBuf>,
    pub reveal: Option<&'a Path>,
    pub reveal_pending: &'a mut bool,
    pub statuses: &'a HashMap<PathBuf, String>,
    pub no_timeline: &'a std::collections::HashSet<PathBuf>,
    pub info: &'a mut info::Inspector,
}

pub(super) fn add(roots: &mut Vec<Node>, paths: impl IntoIterator<Item = PathBuf>) {
    for path in paths {
        let path = fs::canonicalize(&path).unwrap_or(path);
        if !roots.iter().any(|node| node.path == path) {
            let directory = path.is_dir();
            roots.push(Node::new(path, directory));
        }
    }
    // Keep each explicitly chosen root. Never infer or merge a common ancestor.
    roots.sort_by_cached_key(|node| (!node.directory, node.path.to_string_lossy().to_lowercase()));
}

fn read_directory(path: &Path) -> Result<Vec<Node>, String> {
    let mut nodes = Vec::new();
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let info = fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if info.file_type().is_symlink() {
            continue;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if info.file_attributes() & 0x400 != 0 {
                continue;
            }
        }
        if info.is_dir() || info.is_file() && supported(&entry.path()) {
            nodes.push(Node::new(entry.path(), info.is_dir()));
        }
    }
    nodes.sort_by_cached_key(|node| {
        (
            !node.directory,
            node.path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase(),
        )
    });
    Ok(nodes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roots_remain_independent_and_directories_precede_standalone_files() {
        let temp = super::super::tests::Temp::new();
        let a = temp.0.join("a");
        let b = temp.0.join("b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        let file = temp.0.join("0.anim");
        fs::write(&file, "").unwrap();
        let mut roots = Vec::new();
        add(&mut roots, [file.clone(), b.clone(), a.clone(), file]);
        assert_eq!(roots.len(), 3);
        assert!(roots[0].directory && roots[1].directory && !roots[2].directory);
        assert!(
            roots
                .iter()
                .all(|r| r.path != fs::canonicalize(&temp.0).unwrap())
        );
        fs::create_dir(a.join("z")).unwrap();
        fs::write(a.join("a.anim"), "").unwrap();
        fs::write(a.join("meta.txt"), "").unwrap();
        let nodes = read_directory(&a).unwrap();
        assert_eq!(nodes.len(), 2);
        assert!(nodes[0].directory);
    }
}
