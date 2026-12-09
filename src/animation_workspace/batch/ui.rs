use super::*;
use crate::localization::tr;

struct Panel {
    open: bool,
    roots: Vec<tree::Node>,
    reports: PathBuf,
    export: bool,
    destination: Option<PathBuf>,
    tolerance: f64,
    recursive: bool,
    confirm_replace: bool,
    pending: Option<mpsc::Receiver<Progress>>,
    total: usize,
    completed: usize,
    failed: usize,
    started: Option<std::time::Instant>,
    elapsed: std::time::Duration,
    current: Option<PathBuf>,
    reveal: Option<PathBuf>,
    reveal_pending: bool,
    selected: Option<PathBuf>,
    statuses: HashMap<PathBuf, String>,
    no_timeline: std::collections::HashSet<PathBuf>,
    results: Vec<Arc<FileReport>>,
    info: info::Inspector,
    preview: preview::Preview,
    follow: bool,
    message: String,
    stage: &'static str,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            open: false,
            roots: Vec::new(),
            reports: default_report_directory(),
            export: false,
            destination: None,
            tolerance: 0.001,
            recursive: false,
            confirm_replace: false,
            pending: None,
            total: 0,
            completed: 0,
            failed: 0,
            started: None,
            elapsed: std::time::Duration::ZERO,
            current: None,
            reveal: None,
            reveal_pending: false,
            selected: None,
            statuses: HashMap::new(),
            no_timeline: Default::default(),
            results: Vec::new(),
            info: Default::default(),
            preview: Default::default(),
            follow: true,
            message: String::new(),
            stage: "等待开始",
        }
    }
}
fn panel() -> &'static Mutex<Panel> {
    static STATE: OnceLock<Mutex<Panel>> = OnceLock::new();
    STATE.get_or_init(Default::default)
}
pub(crate) fn open(ctx: &egui::Context) {
    panel().lock().unwrap().open = true;
    crate::native_window::wake(ctx, window_id());
}
pub(crate) fn add_files(ctx: &egui::Context, files: Vec<PathBuf>) {
    let mut state = panel().lock().unwrap();
    tree::add(&mut state.roots, files.into_iter().filter(|p| supported(p)));
    state.open = true;
    crate::native_window::wake(ctx, window_id());
}

impl Panel {
    fn accept(&mut self, event: Progress) {
        match event {
            Progress::Discovering => self.stage = "正在扫描文件…",
            Progress::Queued(total) => {
                self.total = total;
                self.stage = "正在处理…";
            }
            Progress::Started { index, total, path } => {
                self.total = total;
                self.completed = index.saturating_sub(1);
                self.current = Some(path.clone());
                self.reveal = Some(path);
                self.reveal_pending = true;
                self.stage = "正在处理…";
            }
            Progress::Finished { index, file } => {
                self.completed = index;
                if file.error.is_some() {
                    self.failed += 1;
                }
                self.statuses
                    .insert(file.source.clone(), file.status.clone());
                self.results.push(file);
                self.current = None;
            }
            Progress::WritingReports => {
                self.stage = "正在写入报告…";
                self.current = None;
            }
            Progress::Complete { result, elapsed } => {
                self.elapsed = elapsed;
                self.started = None;
                self.current = None;
                match result {
                    Ok(report) => {
                        self.total = report.files.len();
                        self.completed = self.total;
                        self.stage = "处理完成";
                        self.message = self.reports.join("report.csv").display().to_string();
                    }
                    Err(error) => {
                        self.stage = "批量处理失败";
                        self.message = error;
                    }
                }
                self.pending = None;
            }
        }
    }
    fn start(&mut self, ctx: &egui::Context) {
        for root in &mut self.roots {
            root.refresh();
        }
        if self.reports.exists() {
            self.reports = self
                .reports
                .parent()
                .unwrap_or(Path::new("."))
                .join(unique_folder("clipopt-report"));
        }
        let inputs = self.roots.iter().map(|root| root.path.clone()).collect();
        let output = self.reports.clone();
        let recursive = self.recursive;
        let tolerance = self.tolerance;
        let mode = if self.export {
            SaveMode::Export(self.destination.clone().unwrap())
        } else {
            SaveMode::InPlace
        };
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.total = 0;
        self.completed = 0;
        self.failed = 0;
        self.current = None;
        self.reveal = None;
        self.statuses.clear();
        self.results.clear();
        self.message.clear();
        self.stage = "正在扫描文件…";
        let started = std::time::Instant::now();
        self.started = Some(started);
        self.elapsed = std::time::Duration::ZERO;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(|| {
                run_with_progress(inputs, output, recursive, tolerance, mode, |event| {
                    let _ = tx.send(event);
                })
            })
            .unwrap_or_else(|_| Err("Batch worker panicked".into()));
            let _ = tx.send(Progress::Complete {
                result,
                elapsed: started.elapsed(),
            });
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            ctx.request_repaint_of(egui::ViewportId(window_id()));
        });
    }
}

pub(crate) fn show(ctx: &egui::Context) {
    let mut state = panel().lock().unwrap();
    // Bound each drain so very large batches cannot monopolize the UI thread.
    for _ in 0..256 {
        let event = state.pending.as_ref().map(|rx| rx.try_recv());
        match event {
            Some(Ok(event)) => {
                if let Progress::Finished { file, .. } = &event
                    && let Some(path) = file.replaced_source()
                {
                    crate::animation_workspace::revisions::publish(ctx, path);
                }
                if let Progress::Finished { file, .. } = &event {
                    state
                        .info
                        .committed(file, crate::animation_workspace::revisions::generation(ctx));
                }
                state.accept(event);
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                let elapsed = state.started.map_or(state.elapsed, |start| start.elapsed());
                state.accept(Progress::Complete {
                    result: Err("Batch worker disconnected".into()),
                    elapsed,
                });
                break;
            }
            _ => break,
        }
    }
    if state.pending.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    let selected = state.selected.clone();
    let running = state.pending.is_some();
    state.info.poll(ctx, running);
    state.preview.select(selected.as_deref());
    state.preview.poll(ctx);
    if let Some((path, available)) = state
        .preview
        .availability()
        .map(|(path, available)| (path.to_path_buf(), available))
    {
        if available {
            state.no_timeline.remove(&path);
        } else {
            state.no_timeline.insert(path);
        }
    }
    if !state.open {
        return;
    }
    let mut visible = true;
    crate::native_window::Window::new(tr("Clip批量优化"))
        .id(window_id())
        .open(&mut visible)
        .default_width(1100.0)
        .default_height(760.0)
        .min_width(780.0)
        .min_height(580.0)
        .resizable(true)
        .scrollable(false)
        .solid_scroll()
        .show(ctx, |ui| contents(ui, &mut state));
    if !visible {
        state.confirm_replace = false;
    }
    state.open = visible;
}

fn contents(ui: &mut egui::Ui, state: &mut Panel) {
    let ctx = ui.ctx().clone();
    let drop_bounds = ui.max_rect();
    let drop_target = ctx.viewport_id() == egui::ViewportId(window_id())
        || ctx.embed_viewports()
            && crate::native_window::file_drop_position(&ctx)
                .or_else(|| ctx.input(|input| input.pointer.latest_pos()))
                .is_some_and(|point| drop_bounds.contains(point));
    let hovering = drop_target && ctx.input(|input| !input.raw.hovered_files.is_empty());
    let supported_hover = hovering
        && ctx.input(|input| {
            input
                .raw
                .hovered_files
                .iter()
                .filter_map(|file| file.path.as_ref())
                .any(|path| path.is_dir() || supported(path))
        });
    if drop_target {
        let files = ctx.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
        let paths = dropped_inputs(files);
        if !paths.is_empty() {
            // Only extend the next job's roots; a running worker owns its input snapshot.
            state.confirm_replace = false;
            tree::add(&mut state.roots, paths);
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }
    let idle = state.pending.is_none();
    let start = toolbar(ui, state, idle);
    ui.separator();
    if start {
        if state.export {
            state.start(&ctx);
        } else {
            state.confirm_replace = true;
        }
    }
    crate::egui_compat::Panel::left("clip_batch_input_tree")
        .default_width(320.0)
        .width_range(210.0..=520.0)
        .resizable(true)
        .show_inside(ui, |ui| {
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("添加文件…")).clicked()
                        && let Some(paths) = rfd::FileDialog::new()
                            .add_filter("Animation", &["anim", "fbx"])
                            .pick_files()
                    {
                        tree::add(&mut state.roots, paths);
                    }
                    if ui.button(tr("添加目录…")).clicked()
                        && let Some(path) = rfd::FileDialog::new().pick_folder()
                    {
                        tree::add(&mut state.roots, [path]);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut state.recursive, tr("递归扫描子目录"));
                    if ui.button(tr("清空列表")).clicked() {
                        state.roots.clear();
                        state.selected = None;
                        state.info.clear();
                    }
                });
            });
            ui.separator();
            ui.strong(tr("待处理文件"));
            ui.small(tr("目录优先；单选文件查看时间轴"));
            egui::ScrollArea::both()
                .id_salt("clip_batch_tree_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut view = tree::View {
                        current: state.current.as_deref(),
                        selected: &mut state.selected,
                        reveal: state.reveal.as_deref(),
                        reveal_pending: &mut state.reveal_pending,
                        statuses: &state.statuses,
                        no_timeline: &state.no_timeline,
                        info: &mut state.info,
                    };
                    for root in &mut state.roots {
                        root.show(ui, &mut view, true);
                    }
                    if state.roots.is_empty() {
                        ui.weak(tr("添加或拖入文件／目录以开始"));
                    }
                });
        });
    crate::egui_compat::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(tr("处理进度"));
                ui.label(tr(state.stage));
                let seconds = state
                    .started
                    .map_or(state.elapsed, |start| start.elapsed())
                    .as_secs();
                ui.label(format!(
                    "{} {} {} {:02} {}",
                    tr("总耗时"),
                    seconds / 60,
                    tr("分钟"),
                    seconds % 60,
                    tr("秒")
                ));
                if state.pending.is_some() {
                    ui.spinner();
                }
            });
            let fraction = if state.total == 0 {
                0.0
            } else {
                state.completed as f32 / state.total as f32
            };
            ui.add(
                egui::ProgressBar::new(fraction)
                    .text(format!(
                        "{} / {}    {}: {}",
                        state.completed,
                        state.total,
                        tr("失败"),
                        state.failed
                    ))
                    .desired_width(ui.available_width()),
            );
            if let Some(path) = &state.current {
                ui.add(egui::Label::new(path.display().to_string()).truncate())
                    .on_hover_text(path.display().to_string());
            }
            if !state.message.is_empty() {
                ui.add(egui::Label::new(&state.message).truncate())
                    .on_hover_text(&state.message);
            }
            ui.separator();
            if state.selected.is_some() {
                let maximum = (ui.available_height() - 100.0).max(180.0);
                crate::egui_compat::Panel::bottom("clip_batch_selected_timeline")
                    .default_height(280.0_f32.min(maximum))
                    .height_range(180.0..=maximum)
                    .resizable(true)
                    .show_inside(ui, |ui| {
                        state.preview.show(ui);
                    });
            }
            crate::egui_compat::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show_inside(ui, |ui| log(ui, state));
        });
    // Selection and current processing are independent: browsing never changes the job.
    state.preview.select(state.selected.as_deref());
    if state.confirm_replace && idle && !ctx.input(|i| i.viewport().close_requested()) {
        let mut confirmed = false;
        let modal =
            egui::Modal::new(egui::Id::new("batch_clip_replace_confirmation")).show(&ctx, |ui| {
                ui.set_width(440.0);
                ui.vertical_centered(|ui| {
                    ui.heading(tr("确认原位替换"));
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(tr(
                            "批量优化将原位替换文件，不创建备份；报告另存，元文件保持不变。",
                        ))
                        .wrap()
                        .halign(egui::Align::Center),
                    );
                    ui.add_space(14.0);
                    let width = ui.available_width();
                    let button_width = 140.0_f32.min((width - ui.spacing().item_spacing.x) / 2.0);
                    ui.horizontal(|ui| {
                        ui.add_space(
                            ((width - button_width * 2.0 - ui.spacing().item_spacing.x) / 2.0)
                                .max(0.0),
                        );
                        if ui
                            .add_sized([button_width, 40.0], egui::Button::new(tr("取消")))
                            .clicked()
                        {
                            state.confirm_replace = false;
                        }
                        if ui
                            .add_sized([button_width, 40.0], egui::Button::new(tr("确定")))
                            .clicked()
                        {
                            confirmed = true;
                            state.confirm_replace = false;
                        }
                    });
                    ui.add_space(4.0);
                });
            });
        if modal.should_close() {
            state.confirm_replace = false;
        }
        if confirmed {
            state.start(&ctx);
        }
    }
    if hovering {
        let label = if !supported_hover {
            "仅支持目录和 .anim／FBX 文件"
        } else if state.pending.is_some() {
            "松开以加入列表，供下一批处理"
        } else {
            "松开以添加目录或 .anim／FBX 文件"
        };
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("clip_batch_drop_hint"),
        ));
        painter.rect_filled(drop_bounds, 6.0, egui::Color32::from_black_alpha(155));
        painter.text(
            drop_bounds.center(),
            egui::Align2::CENTER_CENTER,
            tr(label),
            egui::TextStyle::Heading.resolve(ui.style()),
            if supported_hover {
                egui::Color32::WHITE
            } else {
                egui::Color32::LIGHT_RED
            },
        );
    }
}

fn toolbar(ui: &mut egui::Ui, state: &mut Panel, idle: bool) -> bool {
    let mut start = false;
    let label = tr("开始批量优化");
    let font = egui::FontId::proportional(16.0);
    let button_width = (ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, egui::Color32::WHITE)
        .size()
        .x
        + 32.0)
        .max(160.0);
    let threshold_width = ui
        .painter()
        .layout_no_wrap(
            tr("误差阈值").to_owned(),
            egui::TextStyle::Body.resolve(ui.style()),
            ui.visuals().text_color(),
        )
        .size()
        .x
        + 80.0;
    let action_width = threshold_width + button_width + ui.spacing().item_spacing.x * 2.0;
    let left_width = (ui.available_width() - action_width - ui.spacing().item_spacing.x).max(180.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(left_width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(left_width);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(idle, egui::Button::new(tr("选择报告位置…")))
                        .clicked()
                        && let Some(parent) = rfd::FileDialog::new().pick_folder()
                    {
                        state.reports = parent.join(unique_folder("clipopt-report"));
                    }
                    ui.checkbox(&mut state.follow, tr("跟随最新进度"));
                });
                ui.horizontal(|ui| {
                    ui.weak(tr("报告"));
                    ui.add(egui::Label::new(state.reports.display().to_string()).truncate())
                        .on_hover_text(state.reports.display().to_string());
                });
                ui.add_enabled_ui(idle, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut state.export, tr("输出到其他目录"));
                        if ui
                            .add_enabled(state.export, egui::Button::new("..."))
                            .on_hover_text(tr("选择输出目录…"))
                            .clicked()
                            && let Some(parent) = rfd::FileDialog::new().pick_folder()
                        {
                            state.destination = Some(parent);
                        }
                        if !state.export {
                            ui.colored_label(
                                egui::Color32::from_rgb(100, 190, 130),
                                tr("默认原位替换"),
                            );
                        }
                    });
                    if state.export {
                        if let Some(path) = &state.destination {
                            ui.label(path.display().to_string());
                        } else {
                            ui.colored_label(
                                egui::Color32::from_rgb(240, 80, 80),
                                tr("输出到其他目录必须设置一个目录地址."),
                            );
                        }
                    }
                });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(action_width, 44.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                let enabled = idle
                    && !state.roots.is_empty()
                    && (!state.export || state.destination.is_some());
                let text = egui::RichText::new(label).size(16.0).strong();
                let button = if enabled {
                    egui::Button::new(text.color(egui::Color32::WHITE))
                        .fill(egui::Color32::from_rgb(35, 145, 70))
                } else {
                    egui::Button::new(text).fill(ui.visuals().widgets.noninteractive.bg_fill)
                };
                start = ui
                    .add_enabled_ui(enabled, |ui| ui.add_sized([button_width, 44.0], button))
                    .inner
                    .clicked();
                ui.add_enabled_ui(idle, |ui| {
                    ui.add(
                        egui::DragValue::new(&mut state.tolerance)
                            .range(0.0..=1000.0)
                            .speed(0.0001)
                            .max_decimals(6),
                    )
                    .on_hover_text(tr(
                        "沿用单 Clip 的误差单位与保守跳过规则；FBX 旋转误差单位为度。",
                    ));
                    ui.label(tr("误差阈值"));
                });
            },
        );
    });
    start
}
fn dropped_inputs(files: Vec<egui::DroppedFileHandle>) -> Vec<PathBuf> {
    files
        .into_iter()
        .filter_map(|file| crate::egui_compat::dropped_path(&file))
        .filter(|path| path.is_dir() || supported(path))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dropped_directories_and_animation_files_mix_deduplicate_and_keep_directory_first() {
        let temp = super::super::tests::Temp::new();
        let folder = temp.0.join("z_folder");
        fs::create_dir(&folder).unwrap();
        let anim = temp.0.join("a.anim");
        let fbx = temp.0.join("b.FBX");
        let image = temp.0.join("c.png");
        for path in [&anim, &fbx, &image] {
            fs::write(path, "").unwrap();
        }
        let files = [
            anim.clone(),
            image,
            folder.clone(),
            fbx.clone(),
            anim.clone(),
        ]
        .into_iter()
        .map(|path| std::sync::Arc::new(crate::egui_compat::TestDroppedFile(path)) as egui::DroppedFileHandle)
        .chain([std::sync::Arc::new(crate::egui_compat::TestDroppedFile(PathBuf::new())) as egui::DroppedFileHandle])
        .collect();
        let paths = dropped_inputs(files);
        assert_eq!(paths.len(), 4);
        let mut roots = Vec::new();
        tree::add(&mut roots, paths);
        assert_eq!(roots.len(), 3);
        assert_eq!(roots[0].path, fs::canonicalize(folder).unwrap());
        assert_eq!(roots[1].path, fs::canonicalize(anim).unwrap());
        assert_eq!(roots[2].path, fs::canonicalize(fbx).unwrap());
    }
}

fn unique_folder(prefix: &str) -> String {
    format!(
        "{prefix}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
fn log(ui: &mut egui::Ui, state: &Panel) {
    if state.results.is_empty() {
        ui.weak(tr("处理结果将在这里实时显示"));
    }
    let row_height =
        ui.text_style_height(&egui::TextStyle::Body) * 3.0 + ui.spacing().item_spacing.y * 4.0;
    egui::ScrollArea::vertical()
        .id_salt("clip_batch_progress_stream")
        .auto_shrink([false, false])
        .stick_to_bottom(state.follow)
        .show_rows(ui, row_height, state.results.len(), |ui, range| {
            for index in range {
                let file = &state.results[index];
                ui.allocate_ui_with_layout(
                    egui::vec2(
                        ui.available_width(),
                        row_height - ui.spacing().item_spacing.y,
                    ),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        let status = match file.status.as_str() {
                            "optimized" => tr("已优化"),
                            "unchanged" => tr("无变化"),
                            _ => tr("失败"),
                        };
                        let normal = ui.visuals().text_color();
                        let (red, green, blue) = if ui.visuals().dark_mode {
                            (
                                egui::Color32::from_rgb(235, 95, 95),
                                egui::Color32::from_rgb(100, 190, 130),
                                egui::Color32::from_rgb(100, 170, 245),
                            )
                        } else {
                            (
                                egui::Color32::from_rgb(190, 45, 45),
                                egui::Color32::from_rgb(25, 130, 65),
                                egui::Color32::from_rgb(25, 95, 190),
                            )
                        };
                        let status_color = if file.error.is_some() {
                            ui.visuals().error_fg_color
                        } else {
                            normal
                        };
                        result_line(
                            ui,
                            [
                                (format!("{}  ", index + 1), normal),
                                (format!("[{status}] "), status_color),
                                (
                                    file.source
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .into_owned(),
                                    blue,
                                ),
                            ],
                        )
                        .on_hover_text(file.source.display().to_string());
                        if let Some(error) = &file.error {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(error).color(ui.visuals().error_fg_color),
                                )
                                .truncate(),
                            )
                            .on_hover_text(error);
                        } else {
                            result_line(
                                ui,
                                [
                                    (format!("{}: ", tr("关键帧")), normal),
                                    (file.before_keys.unwrap_or(0).to_string(), red),
                                    (" → ".into(), normal),
                                    (file.after_keys.unwrap_or(0).to_string(), green),
                                    (format!(" (−{})", file.removed_keys.unwrap_or(0)), normal),
                                ],
                            );
                            let saved = file.saved_bytes.unwrap_or(0);
                            let sign = if saved > 0 {
                                "−"
                            } else if saved < 0 {
                                "+"
                            } else {
                                ""
                            };
                            result_line(
                                ui,
                                [
                                    (
                                        crate::app_cache::format_size(
                                            file.before_bytes.unwrap_or(0),
                                        ),
                                        red,
                                    ),
                                    (" → ".into(), normal),
                                    (
                                        crate::app_cache::format_size(
                                            file.after_bytes.unwrap_or(0),
                                        ),
                                        green,
                                    ),
                                    (
                                        format!(
                                            " (Δ {sign}{})",
                                            crate::app_cache::format_size(saved.unsigned_abs())
                                        ),
                                        normal,
                                    ),
                                ],
                            )
                            .on_hover_text(format!(
                                "{} → {} B",
                                file.before_bytes.unwrap_or(0),
                                file.after_bytes.unwrap_or(0)
                            ));
                        }
                    },
                );
            }
        });
}

fn result_line(
    ui: &mut egui::Ui,
    parts: impl IntoIterator<Item = (String, egui::Color32)>,
) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::TextStyle::Body.resolve(ui.style());
    for (text, color) in parts {
        job.append(
            &text,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color,
                ..Default::default()
            },
        );
    }
    ui.add(egui::Label::new(job).truncate())
}
