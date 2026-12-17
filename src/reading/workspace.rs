use super::{
    engine::{self, Book},
    library::{self, Library, Record},
    narration::Narrator,
    paragraphs::{self, Paragraph},
    public_pages, regroup,
};
use crate::{
    background_tasks::{Outcome, Progress, Target, Task},
    localization::tr,
};
use eframe::egui;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

mod search;

enum Output {
    Listing(Vec<Book>, usize),
    Categories(String, Vec<(String, String)>),
    Detail(Book),
    DetailFailure(Book, String),
    Added(Record, bool),
    Body(String, usize, String, bool, Option<Arc<regroup::Index>>),
}
enum Event<T = Output> {
    Progress(String),
    Transfer(u64, u64, usize, bool),
    Done(Result<T, String>),
}
fn chapter_limits(source: Option<&Value>) -> (usize, Duration) {
    let rate = source
        .and_then(|s| s.get("concurrentRate"))
        .unwrap_or(&Value::Null);
    let raw = rate.as_str().unwrap_or("").trim();
    let (workers, ms) = if let Some((count, period)) = raw.split_once(['/', ',']) {
        let count = count.trim().parse::<u64>().unwrap_or(1).max(1);
        let period = period.trim().parse::<u64>().unwrap_or(500);
        (count.min(8) as usize, period.div_ceil(count))
    } else {
        match rate
            .as_u64()
            .or_else(|| raw.parse::<u64>().ok())
            .unwrap_or(0)
        {
            0 => (8, 0),
            n @ 1..=16 => (n.min(8) as usize, 0),
            ms => (1, ms),
        }
    };
    (workers, Duration::from_millis(ms))
}

fn wait_for_chapter(cancel: &AtomicBool, delay: Duration) -> Result<(), String> {
    wait_for_worker(cancel, cancel, delay)
}

fn wait_for_worker(
    cancel: &AtomicBool,
    stopped: &AtomicBool,
    delay: Duration,
) -> Result<(), String> {
    let start = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) || stopped.load(Ordering::Relaxed) {
            return Err(tr("任务已取消").into());
        }
        let remaining = delay.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(());
        }
        std::thread::sleep(remaining.min(Duration::from_millis(50)));
    }
}

fn fetch_batch_chapter(
    mut fetch: impl FnMut() -> Result<String, String>,
    mut before_retry: impl FnMut(usize, Duration) -> Result<(), String>,
) -> Result<String, String> {
    let mut result = fetch();
    for (attempt, seconds) in [(1, 2), (2, 6)] {
        if result.is_ok() || result.as_ref().is_err_and(|e| public_pages::terminal(e)) {
            break;
        }
        before_retry(attempt, Duration::from_secs(seconds))?;
        result = fetch();
    }
    result
}

fn merge_page(current: &mut Vec<Book>, incoming: Vec<Book>, page: usize) -> bool {
    if page == 1 {
        current.clear();
    }
    let before = current.len();
    let mut seen: HashSet<_> = current
        .iter()
        .map(|book| (book.source.clone(), book.url.clone()))
        .collect();
    for book in incoming {
        if seen.insert((book.source.clone(), book.url.clone())) {
            current.push(book);
        }
    }
    current.len() > before
}
fn reached_bottom(
    armed: &mut bool,
    bottom: bool,
    scrollable: bool,
    restoring: bool,
    enabled: bool,
) -> bool {
    if restoring || !scrollable {
        *armed = false;
        return false;
    }
    if bottom {
        let advance = *armed && enabled;
        *armed = false;
        advance
    } else {
        *armed = true;
        false
    }
}
struct Job<T = Output> {
    receiver: mpsc::Receiver<Event<T>>,
    cancel: Arc<AtomicBool>,
    online: bool,
    progress: Option<(u64, u64, usize, bool)>,
}
impl<T: Send + 'static> Job<T> {
    fn spawn(
        ctx: &egui::Context,
        script_root: PathBuf,
        run: impl FnOnce(mpsc::Sender<Event<T>>, Arc<AtomicBool>) -> Result<T, String> + Send + 'static,
    ) -> Self {
        Self::spawn_with_flag(ctx, script_root, Arc::new(AtomicBool::new(false)), run)
    }
    fn spawn_with_flag(
        ctx: &egui::Context,
        script_root: PathBuf,
        cancel: Arc<AtomicBool>,
        run: impl FnOnce(mpsc::Sender<Event<T>>, Arc<AtomicBool>) -> Result<T, String> + Send + 'static,
    ) -> Self {
        let (sender, receiver) = mpsc::channel();
        let flag = cancel.clone();
        let ctx = ctx.clone();
        let job = Job {
            receiver,
            cancel,
            online: false,
            progress: None,
        };
        std::thread::spawn(move || {
            super::script::worker(script_root, flag.clone());
            let result = run(sender.clone(), flag);
            let _ = sender.send(Event::Done(result));
            ctx.request_repaint();
        });
        job
    }
}

// Update the global task from the worker even when the reading tab is hidden.
struct TransferSender {
    local: mpsc::Sender<Event<String>>,
    progress: Arc<Mutex<Progress>>,
}
impl TransferSender {
    fn send(&self, event: Event<String>) -> Result<(), mpsc::SendError<Event<String>>> {
        {
            let mut p = self.progress.lock().unwrap();
            match &event {
                Event::Progress(stage) => {
                    if stage == tr("正在写入 TXT") || stage == tr("请在阅读页确认缺失章节")
                    {
                        p.fraction = None;
                    }
                    p.stage = stage.clone();
                }
                Event::Transfer(done, total, failed, bytes) => {
                    p.fraction = (*total > 0).then(|| *done as f32 / *total as f32);
                    p.stage = if *bytes {
                        format!("{:.1} MiB", *done as f64 / 1048576.0)
                    } else if *failed > 0 {
                        format!("{done}/{total} · {} {failed}", tr("失败"))
                    } else {
                        format!("{done}/{total}")
                    };
                }
                Event::Done(_) => {}
            }
        }
        self.local.send(event)
    }
}
fn background_transfer(
    ctx: &egui::Context,
    root: PathBuf,
    kind: &'static str,
    name: String,
    target: PathBuf,
    run: impl FnOnce(TransferSender, Arc<AtomicBool>) -> Result<String, String> + Send + 'static,
) -> Job<String> {
    let cancel = Arc::new(AtomicBool::new(false));
    let progress = Arc::new(Mutex::new(Progress {
        stage: tr(kind).into(),
        fraction: None,
        cancellable: true,
    }));
    let state = progress.clone();
    let stop = cancel.clone();
    let stopping = cancel.clone();
    let task = Task::start(
        ctx,
        kind,
        name,
        move || {
            let p = state.lock().unwrap();
            Progress {
                stage: p.stage.clone(),
                fraction: p.fraction,
                cancellable: !stopping.load(Ordering::Relaxed),
            }
        },
        Some(Box::new(move || stop.store(true, Ordering::Relaxed))),
    );
    Job::spawn_with_flag(ctx, root, cancel, move |local, flag| {
        let result = run(TransferSender { local, progress }, flag.clone());
        task.finish(match &result {
            Ok(_) => Outcome::Complete(Some(Target::File(target))),
            Err(_) if flag.load(Ordering::Relaxed) => Outcome::Cancelled,
            Err(error) => Outcome::Failed(error.clone()),
        });
        result
    })
}

#[derive(Clone, Copy)]
enum GapAction {
    Cancel,
    Retry,
    Export,
}
struct GapPrompt {
    names: Vec<String>,
    destination: PathBuf,
    can_export: bool,
    reply: mpsc::Sender<GapAction>,
}
impl GapPrompt {
    fn show(&self, ui: &egui::Ui) -> Option<GapAction> {
        let mut answer = None;
        let modal = egui::Modal::new(ui.scope_id().with("missing_export")).show(ui.ctx(), |ui| {
            ui.set_width(460f32.min(ui.ctx().content_rect().width() * 0.88));
            ui.vertical_centered(|ui| {
                ui.heading(format!("{} · {}", tr("缺失章节"), self.names.len()));
                ui.add_space(8.);
                ui.label(tr(if self.can_export {
                    "重试仅下载缺失章节。继续导出将跳过以下章节。"
                } else {
                    "没有可导出的正文，请重试。"
                }));
                ui.label(self.destination.display().to_string());
                ui.add_space(8.);
                egui::ScrollArea::vertical()
                    .max_height(ui.ctx().content_rect().height() * 0.4)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            for title in &self.names {
                                ui.label(title);
                            }
                        });
                    });
                ui.add_space(14.);
                let width = ((ui.available_width() - 20.) / 3.).min(130.);
                let size = egui::vec2(width, 34.);
                ui.allocate_ui_with_layout(
                    egui::vec2(width * 3. + 20., 34.),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 10.;
                        for (label, action, enabled) in [
                            ("取消", GapAction::Cancel, true),
                            ("重试", GapAction::Retry, true),
                            ("继续导出", GapAction::Export, self.can_export),
                        ] {
                            if ui
                                .add_enabled(enabled, egui::Button::new(tr(label)).min_size(size))
                                .clicked()
                            {
                                answer = Some(action);
                            }
                        }
                    },
                );
            });
        });
        if modal.should_close() {
            Some(GapAction::Cancel)
        } else {
            answer
        }
    }
}
#[derive(Default)]
struct BookTransfer {
    prompts: Option<mpsc::Receiver<GapPrompt>>,
    prompt: Option<GapPrompt>,
    threads: Arc<AtomicUsize>,
    job: Option<Job<String>>,
    title: String,
    status: String,
    error: bool,
}
impl BookTransfer {
    fn poll(&mut self) {
        if let Some(prompt) = self.prompts.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.prompt = Some(prompt);
        }
        let Some(job) = &mut self.job else { return };
        let result = loop {
            match job.receiver.try_recv() {
                Ok(Event::Progress(message)) => self.status = message,
                Ok(Event::Transfer(done, total, failed, bytes)) => {
                    job.progress = Some((done, total, failed, bytes))
                }
                Ok(Event::Done(result)) => break result,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    break Err(tr("阅读任务中断，请重试").into());
                }
            }
        };
        self.status = match result {
            Ok(message) => message,
            Err(_) if job.cancel.load(Ordering::Relaxed) => tr(if self.prompts.is_some() {
                "任务已取消，已缓存章节保留"
            } else {
                "任务已取消"
            })
            .into(),
            Err(error) => {
                self.error = true;
                error
            }
        };
        self.job = None;
        self.prompt = None;
        self.prompts = None;
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        self.poll();
        if self.job.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        if let Some(prompt) = &self.prompt {
            if let Some(answer) = prompt.show(ui) {
                let _ = prompt.reply.send(answer);
                self.prompt = None;
            }
            return;
        }
        if let Some(job) = &self.job {
            ui.spinner()
                .on_hover_text(format!("{}\n{}", self.title, self.status));
            transfer_label(ui, job);
            if ui
                .button(tr("取消下载"))
                .on_hover_text(&self.title)
                .clicked()
            {
                job.cancel.store(true, Ordering::Relaxed);
            }
        } else if !self.status.is_empty() {
            super::status_badge(ui, &format!("{}\n{}", self.status, self.title), self.error);
            if ui.small_button("×").clicked() {
                self.status.clear();
            }
        }
    }
}

fn transfer_label<T>(ui: &mut egui::Ui, job: &Job<T>) {
    if let Some((done, total, failed, bytes)) = job.progress {
        let mut label = if total > 0 {
            format!(
                "{:.0}%",
                (done as f64 / total as f64 * 100.0).clamp(0.0, 100.0)
            )
        } else if bytes {
            format!("{:.1} MiB", done as f64 / 1048576.0)
        } else {
            done.to_string()
        };
        if failed > 0 {
            label.push_str(&format!(" · {} {failed}", tr("失败")));
        }
        let detail = if bytes {
            format!("{done} / {total} bytes")
        } else {
            format!("{done} / {total} · {} {failed}", tr("失败"))
        };
        ui.label(label).on_hover_text(detail);
    }
}

// Both toolbars lay out from the right edge.
fn chapter_buttons(
    ui: &mut egui::Ui,
    index: usize,
    count: usize,
    ready: bool,
    target: &mut Option<usize>,
) {
    if ui
        .add_enabled(ready && index + 1 < count, egui::Button::new(tr("下一章")))
        .clicked()
    {
        *target = Some(index + 1);
    }
    if ui
        .add_enabled(ready && index > 0, egui::Button::new(tr("上一章")))
        .clicked()
    {
        *target = index.checked_sub(1);
    }
}

fn resume_chapter(record: &Record) -> Option<(usize, &str)> {
    if record.position.updated_at == 0 || record.chapters.is_empty() {
        return None;
    }
    let index = record.position.chapter.min(record.chapters.len() - 1);
    Some((index + 1, &record.chapters[index].title))
}

fn cover_badge(
    ui: &mut egui::Ui,
    position: egui::Pos2,
    text: &str,
    maximum: f32,
    font: egui::FontId,
) {
    let mut job = egui::text::LayoutJob::simple(
        text.to_owned(),
        font,
        egui::Color32::WHITE,
        (maximum - 8.0).max(1.0),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let label = ui.painter().layout_job(job);
    let badge = egui::Rect::from_min_size(
        position,
        egui::vec2((label.size().x + 8.0).min(maximum), 23.0),
    );
    let painter = ui.painter().with_clip_rect(badge.intersect(ui.clip_rect()));
    painter.rect_filled(badge, 4, egui::Color32::from_black_alpha(180));
    painter.galley(
        egui::pos2(badge.left() + 4.0, badge.center().y - label.size().y / 2.0),
        label,
        egui::Color32::WHITE,
    );
    ui.interact(
        badge,
        ui.id().with((
            "reading_card_badge",
            position.x.to_bits(),
            position.y.to_bits(),
        )),
        egui::Sense::hover(),
    )
    .on_hover_text(text);
}

struct Reader {
    sample: bool,
    layout: Option<Arc<regroup::Index>>,
    id: String,
    chapter: usize,
    paragraphs: Vec<Paragraph>,
    narration: Narrator,
    character_count: usize,
    scroll_offset: f32,
    heights: paragraphs::Heights,
    bottom_armed: bool,
    restore: Option<usize>,
}
// Decode non-ASCII UTF-8 in paths and query parameters for display only.
fn download_tooltip(url: &str) -> String {
    static ENCODED: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)(?:%[89a-f][0-9a-f])+").unwrap());
    let end = url.find('#').unwrap_or(url.len());
    let mut display = ENCODED
        .replace_all(&url[..end], |caps: &regex::Captures<'_>| {
            let bytes = caps[0]
                .split('%')
                .skip(1)
                .filter_map(|hex| u8::from_str_radix(hex, 16).ok())
                .collect();
            match String::from_utf8(bytes) {
                Ok(text)
                    if text.chars().all(|c| {
                        c.is_alphanumeric()
                            || c.is_ascii_punctuation()
                            || matches!(
                                c,
                                '《' | '》'
                                    | '（'
                                    | '）'
                                    | '：'
                                    | '，'
                                    | '、'
                                    | '。'
                                    | '·'
                                    | '【'
                                    | '】'
                            )
                    }) =>
                {
                    text
                }
                _ => caps[0].to_owned(),
            }
        })
        .into_owned();
    display.push_str(&url[end..]);
    display
}

fn preview_content(record: &Record, text: &str) -> PreviewContent {
    if let Some(front) = regroup::preview(record, text) {
        PreviewContent {
            title: front.title,
            paragraphs: paragraphs::parse(&front.body),
            author: front.author,
            intro: front.intro,
        }
    } else {
        PreviewContent {
            title: record.chapters[0].title.clone(),
            paragraphs: paragraphs::parse(text),
            author: String::new(),
            intro: String::new(),
        }
    }
}
struct PreviewContent {
    author: String,
    intro: String,
    title: String,
    paragraphs: Vec<Paragraph>,
}
enum PreviewEvent {
    Catalog(Record, bool),
    Done(Result<PreviewContent, String>),
}
fn refreshed_preview_catalog(old: &Record, mut new: Record) -> Option<Record> {
    if old.local || old.id != new.id || new.chapters.len() < old.chapters.len() { return None; }
    let index = old.chapters.get(old.position.chapter)
        .and_then(|current| new.chapters.iter().position(|chapter| chapter.url == current.url));
    if old.position.updated_at > 0 && index.is_none() { return None; }
    new.position = old.position.clone();
    if let Some(index) = index { new.position.chapter = index; }
    else { new.position.chapter = 0; new.position.paragraph = 0; }
    new.favorite = old.favorite;
    new.history_hidden = old.history_hidden;
    Some(new)
}
struct PreviewJob {
    catalog_page: Arc<AtomicUsize>,
    receiver: mpsc::Receiver<PreviewEvent>,
    cancel: Arc<AtomicBool>,
    online: bool,
}
impl Drop for PreviewJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
struct Preview {
    key: String,
    content: Option<PreviewContent>,
    error: String,
    job: Option<PreviewJob>,
}
struct AddressJob {
    key: String,
    receiver: mpsc::Receiver<Result<Vec<super::downloads::Address>, String>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for AddressJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
fn load_preview(
    root: &Path,
    book: &Book,
    record: Option<Record>,
    source: Option<Value>,
    cancel: &AtomicBool,
    refresh: bool,
) -> Result<PreviewContent, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err(tr("任务已取消").into());
    }
    if let Some(record) = &record && (!refresh || record.local) {
        match library::body(root, record, 0) {
            Ok(text) => {
                return Ok(preview_content(record, &text));
            }
            Err(error) if record.local => return Err(error),
            Err(_) => {}
        }
    }
    let source = source.ok_or_else(|| tr("书源已停用或不可用，无法加载试读").to_owned())?;
    let record = if let Some(record) = record {
        record
    } else {
        let (chapters, toc_repeated) = engine::toc(&source, book, cancel)?;
        Record {
            id: library::id(format!("{}\n{}", book.source, book.url).as_bytes()),
            book: book.clone(),
            chapters,
            toc_repeated,
            ..Default::default()
        }
    };
    let chapter = record
        .chapters
        .first()
        .ok_or_else(|| tr("未解析到章节目录").to_owned())?;
    super::script::book(book);
    let text = engine::content(
        &source,
        chapter,
        record.chapters.get(1).map(|chapter| chapter.url.as_str()),
        cancel,
    )?;
    if cancel.load(Ordering::Relaxed) {
        return Err(tr("任务已取消").into());
    }
    library::write(&library::chapter_path(root, &record, 0)?, text.as_bytes())?;
    Ok(preview_content(&record, &text))
}
#[derive(Default)]
pub(super) struct Workspace {
    initialized: bool,
    sources_enabled: bool,
    root: PathBuf,
    project: PathBuf,
    library: Library,
    library_valid: bool,
    dirty: bool,
    last_save: Option<Instant>,
    last_scroll: Option<Instant>,
    pub(super) progress_version: u64,
    portable_progress: HashMap<String, library::Position>,
    error: String,
    reader_external_error: String,
    status: String,
    view: usize,
    source: String,
    source_filter: String,
    categories_cache: HashMap<String, Vec<(String, String)>>,
    source_filter_focus: bool,
    category: usize,
    category_filter: String,
    has_more: bool,
    reset_scroll: bool,
    query: String,
    page: usize,
    books: Vec<Book>,
    results: search::Results,
    search_page: usize,
    search_more: bool,
    search_reset: bool,
    executed_query: String,
    search_source: String,
    selected: Option<Book>,
    visited_detail: Option<String>,
    download_addresses: HashMap<String, Result<Vec<super::downloads::Address>, String>>,
    address_job: Option<AddressJob>,
    intro_expanded: bool,
    preview: Option<Preview>,
    reader: Option<Reader>,
    next_narration: Option<(String, usize)>,
    readers: HashMap<String, Reader>,
    closed_readers: HashSet<String>,
    attempted_reader: String,
    job: Option<Job>,
    transfer: BookTransfer,
    original_download: BookTransfer,
    covers: crate::tvbox::Posters,
    show_toc: bool,
    aggregate: bool,
}
impl Drop for Workspace {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        if let Some(job) = &self.original_download.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        if let Some(job) = &self.transfer.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        if self.dirty && self.library_valid {
            let _ = library::save(&self.root, &self.library);
        }
    }
}
impl Workspace {
    fn resolve_download_address(&mut self, book: &Book, sources: &[Value], ctx: &egui::Context) {
        let result = self
            .address_job
            .as_ref()
            .and_then(|job| match job.receiver.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(tr("下载地址解析中断").into())),
                Err(mpsc::TryRecvError::Empty) => None,
            });
        if let Some(result) = result {
            if let Some(job) = self.address_job.take() {
                self.download_addresses.insert(job.key.clone(), result);
            }
        }
        let key = format!("{}\n{}", book.source, book.url);
        if self.address_job.as_ref().is_some_and(|job| job.key != key) {
            self.address_job = None;
        }
        if self.download_addresses.contains_key(&key) || self.job.is_some() {
            return;
        }
        if self.address_job.as_ref().is_some_and(|job| job.key == key) {
            return;
        }
        let Ok(source) = self.source(sources, &book.source).cloned() else {
            return;
        };
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let root = self.root.clone();
        let book = book.clone();
        let ctx = ctx.clone();
        self.address_job = Some(AddressJob {
            key,
            receiver,
            cancel,
        });
        std::thread::spawn(move || {
            super::script::worker(root, flag.clone());
            let result = super::downloads::resolve(&source, &book, &flag);
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }
    fn begin_preview(&mut self, book: &Book, sources: &[Value], ctx: &egui::Context, refresh: bool) {
        let key = format!("{}\n{}", book.source, book.url);
        let record = self
            .library
            .records
            .iter()
            .find(|record| record.book.url == book.url && record.book.source == book.source)
            .filter(|record| record.local || engine::valid_cached_catalog(&record.book, &record.chapters))
            .filter(|record| record.local || !refresh)
            .cloned();
        let online = record.as_ref().is_none_or(|record| !record.local);
        let source = self.source(sources, &book.source).ok().cloned();
        let root = self.root.clone();
        let book = book.clone();
        let ctx = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let catalog_page = Arc::new(AtomicUsize::new(1));
        self.preview = Some(Preview {
            key,
            content: None,
            error: String::new(),
            job: Some(PreviewJob {
                catalog_page: catalog_page.clone(),
                receiver,
                cancel,
                online,
            }),
        });
        std::thread::spawn(move || {
            super::script::worker(root.clone(), flag.clone());
            let mut book = book;
            let result = (|| {
                let record = if let Some(record) = record {
                    record
                } else {
                    let source = source
                        .as_ref()
                        .ok_or_else(|| tr("书源已停用或不可用，无法加载试读").to_owned())?;
                    if book.toc_url.is_empty() {
                        book = engine::details(source, book.clone())?;
                    }
                    let mut first=None;
                    let catalog=engine::toc_progress(source, &book, &flag, |page| {
                            catalog_page.store(page, Ordering::Relaxed)
                        },&mut first);
                    if let Err(error)=&catalog
                        && !public_pages::terminal(error) && !flag.load(Ordering::Relaxed)
                        && let Some(chapter)=first {
                        // A preview alone must not replace the shelf's real chapter list.
                        catalog_page.store(0,Ordering::Relaxed);
                        super::script::book(&book);
                        let text=engine::content(source,&chapter,None,&flag)?;
                        return Ok(PreviewContent {
                            title:chapter.title,
                            paragraphs:paragraphs::parse(&text),
                            author:String::new(),
                            intro:String::new(),
                        });
                    }
                    let (chapters,toc_repeated)=catalog?;
                    Record {
                        id: library::id(format!("{}\n{}", book.source, book.url).as_bytes()),
                        book: book.clone(),
                        chapters,
                        toc_repeated,
                        ..Default::default()
                    }
                };
                if flag.load(Ordering::Relaxed) {
                    return Err(tr("任务已取消").into());
                }
                catalog_page.store(0, Ordering::Relaxed);
                let _ = sender.send(PreviewEvent::Catalog(record.clone(), refresh));
                ctx.request_repaint();
                load_preview(&root, &book, Some(record), source, &flag, refresh)
            })();
            let _ = sender.send(PreviewEvent::Done(result));
            ctx.request_repaint();
        });
    }
    fn poll_preview(&mut self) {
        let mut disconnected = false;
        let mut messages = Vec::new();
        if let Some(job) = self
            .preview
            .as_ref()
            .and_then(|preview| preview.job.as_ref())
        {
            loop {
                match job.receiver.try_recv() {
                    Ok(message) => messages.push(message),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        for message in messages {
            match message {
                PreviewEvent::Catalog(record, refresh) => {
                    if refresh && let Some(index) = self.library.records.iter().position(|existing| existing.id == record.id)
                        && let Some(updated) = refreshed_preview_catalog(&self.library.records[index], record.clone())
                    {
                        self.library.records[index] = updated;
                        self.dirty = true;
                        self.persist(true);
                    }
                    if !self
                        .library
                        .records
                        .iter()
                        .any(|existing| existing.id == record.id)
                    {
                        if self.selected.as_ref().is_some_and(|book| {
                            book.url == record.book.url && book.source == record.book.source
                        }) {
                            self.selected = Some(record.book.clone());
                        }
                        self.library.records.push(record);
                        self.dirty = true;
                        self.persist(true);
                    }
                }
                PreviewEvent::Done(result) => {
                    if let Some(preview) = &mut self.preview {
                        preview.job = None;
                        match result {
                            Ok(content) => {
                                preview.content = Some(content);
                                preview.error.clear();
                            }
                            Err(error) => preview.error = error,
                        }
                    }
                }
            }
        }
        if disconnected {
            if let Some(preview) = &mut self.preview {
                if preview.job.take().is_some() {
                    preview.error = tr("试读任务中断，请重试").into();
                }
            }
        }
    }
    fn cancel_preview(&mut self) {
        if let Some(preview) = &mut self.preview {
            if preview.job.take().is_some() {
                preview.error = tr("试读已取消").into();
            }
        }
    }
    fn preview_ui(&mut self, ui: &mut egui::Ui, book: &Book, sources: &[Value]) {
        let key = format!("{}\n{}", book.source, book.url);
        let Some(preview) = self.preview.as_mut() else {
            return;
        };
        let mut retry = false;
        ui.horizontal(|ui| {
            ui.strong(tr("第一章试读"));
            if preview.job.is_some() {
                ui.spinner();
                if ui.button(tr("取消")).clicked() {
                    preview.job = None;
                    preview.error = tr("试读已取消").into();
                }
            } else if ui.button(tr("重新加载试读")).clicked() {
                retry = true;
            }
        });
        let height = ui.available_height().max(40.0);
        egui::Frame::group(ui.style())
            .inner_margin(0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.spacing_mut().scroll.floating = false;
                    ui.spacing_mut().scroll.bar_outer_margin = 0.0;
                    egui::ScrollArea::vertical()
                        .id_salt(("reading_preview", &key))
                        .max_height(height)
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                        )
                        .show(ui, |ui| {
                            egui::Frame::new().inner_margin(16).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                if !preview.error.is_empty() {
                                    ui.colored_label(ui.visuals().error_fg_color, &preview.error);
                                } else if let Some(content) = &preview.content {
                                    paragraphs::show(
                                        ui,
                                        &content.title,
                                        &content.paragraphs,
                                        &self.library.settings,
                                        ui.visuals().text_color(),
                                        None,
                                        None,
                                    );
                                } else {
                                    let page = preview
                                        .job
                                        .as_ref()
                                        .map_or(0, |j| j.catalog_page.load(Ordering::Relaxed));
                                    if page > 0 {
                                        ui.label(format!("{} {page}…", tr("正在读取目录页")));
                                    } else {
                                        ui.label(tr("正在加载第一章…"));
                                    }
                                }
                            });
                        });
                });
            });
        if preview.job.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        if retry {
            self.download_addresses.remove(&key);
            self.address_job = None;
            self.begin_preview(book, sources, ui.ctx(), true);
        }
    }
    fn source<'a>(&self, sources: &'a [Value], url: &str) -> Result<&'a Value, String> {
        sources
            .iter()
            .find(|s| {
                engine::field(s, "bookSourceUrl") == url
                    && s["enabled"].as_bool() != Some(false)
                    && s["bookSourceType"].as_u64().unwrap_or(0) == 0
            })
            .ok_or_else(|| tr("对应书源不存在或已停用").into())
    }
    fn start(
        &mut self,
        ctx: &egui::Context,
        run: impl FnOnce(mpsc::Sender<Event>, Arc<AtomicBool>) -> Result<Output, String>
        + Send
        + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        self.cancel_preview();
        self.address_job = None;
        self.error.clear();
        self.status.clear();
        self.job = Some(Job::spawn(ctx, self.root.clone(), run));
    }
    fn start_online(
        &mut self,
        ctx: &egui::Context,
        run: impl FnOnce(mpsc::Sender<Event>, Arc<AtomicBool>) -> Result<Output, String>
        + Send
        + 'static,
    ) {
        self.start(ctx, run);
        if let Some(job) = &mut self.job {
            job.online = true;
        }
    }
    pub(super) fn enable_sources(&mut self, enabled: bool) {
        if self.sources_enabled == enabled {
            return;
        }
        self.sources_enabled = enabled;
        if !enabled {
            self.source.clear();
            self.address_job = None;
            if self
                .preview
                .as_ref()
                .and_then(|preview| preview.job.as_ref())
                .is_some_and(|job| job.online)
            {
                self.cancel_preview();
            }
            self.books.clear();
            self.results = Default::default();
            self.has_more = false;
            self.search_more = false;
            if let Some(job) = &self.original_download.job {
                job.cancel.store(true, Ordering::Relaxed);
            }
            if let Some(job) = &self.transfer.job {
                if job.online {
                    job.cancel.store(true, Ordering::Relaxed);
                }
            }
            if let Some(job) = &self.job {
                if job.online {
                    job.cancel.store(true, Ordering::Relaxed);
                }
            }
        }
    }
    pub(super) fn scrolling(&self) -> bool {
        self.last_scroll
            .is_some_and(|t| t.elapsed() < Duration::from_millis(400))
    }
    fn persist(&mut self, force: bool) {
        if !self.dirty || !self.library_valid {
            return;
        }
        if !force
            && self.last_save.is_some_and(|last| {
                last.elapsed() < Duration::from_secs(if self.scrolling() { 10 } else { 1 })
            })
        {
            return;
        }
        self.last_save = Some(Instant::now());
        match library::save(&self.root, &self.library) {
            Ok(()) => {
                self.dirty = false;
                self.progress_version = self.progress_version.wrapping_add(1);
            }
            Err(error) => self.error = error,
        }
    }
    fn add(&mut self, mut record: Record) {
        if let Some(old) = self
            .library
            .records
            .iter_mut()
            .find(|old| old.id == record.id)
        {
            record.position = old.position.clone();
            *old = record;
        } else {
            self.library.records.push(record);
        }
        for record in &mut self.library.records {
            if let Some(position) = self.portable_progress.get(&record.id) {
                if position.updated_at > record.position.updated_at
                    || record.position.updated_at == 0
                {
                    record.position = position.clone();
                    record.position.chapter = record
                        .position
                        .chapter
                        .min(record.chapters.len().saturating_sub(1));
                }
            }
        }
        self.dirty = true;
        self.persist(true);
    }
    pub(super) fn portable(&mut self, value: &Value) {
        self.portable_progress = serde_json::from_value(value.clone()).unwrap_or_default();
        self.apply_portable();
    }
    fn apply_portable(&mut self) {
        for record in &mut self.library.records {
            if let Some(position) = self.portable_progress.get(&record.id) {
                if position.updated_at > record.position.updated_at {
                    record.position = position.clone();
                    record.position.chapter = record
                        .position
                        .chapter
                        .min(record.chapters.len().saturating_sub(1));
                    self.dirty = true;
                }
            }
        }
    }
    pub(super) fn progress_snapshot(&self) -> Value {
        let values: serde_json::Map<String, Value> = self
            .library
            .records
            .iter()
            .map(|record| {
                (
                    record.id.clone(),
                    serde_json::to_value(&record.position).unwrap(),
                )
            })
            .collect();
        Value::Object(values)
    }
    pub(super) fn flush(&mut self) {
        self.persist(true);
    }
    fn poll(&mut self, ui: &egui::Ui, sources: &[Value]) {
        if let Some(more) = self.results.poll(ui.ctx()) {
            self.search_more = more;
        }
        let mut events = Vec::new();
        let mut disconnected = false;
        if let Some(job) = &self.job {
            loop {
                match job.receiver.try_recv() {
                    Ok(event) => events.push(event),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected && !events.iter().any(|event| matches!(event, Event::Done(_))) {
            self.job = None;
            self.next_narration = None;
            self.error = tr("阅读任务中断，请重试").into();
        }
        for event in events {
            match event {
                Event::Progress(status) => self.status = status,
                Event::Transfer(done, total, failed, bytes) => {
                    if let Some(job) = &mut self.job {
                        job.progress = Some((done, total, failed, bytes));
                    }
                }
                Event::Done(result) => {
                    let cancelled = self
                        .job
                        .as_ref()
                        .is_some_and(|job| job.cancel.load(Ordering::Relaxed));
                    self.job = None;
                    if cancelled || result.is_err() {
                        self.next_narration = None;
                    }
                    if cancelled {
                        self.status = tr("任务已取消，已缓存章节保留").into();
                        continue;
                    }
                    match result {
                        Err(error) => self.error = error,
                        Ok(Output::Categories(source, categories)) => {
                            if self.source != source || self.source(sources, &source).is_err() {
                                continue;
                            }
                            self.category = categories
                                .iter()
                                .position(|(_, url)| *url == self.library.settings.last_category)
                                .or_else(|| {
                                    let old_name = &self.categories_cache.get(&source)?.get(self.category)?.0;
                                    let matches: Vec<_> = categories.iter().enumerate()
                                        .filter(|(_, (name, _))| name == old_name || name.contains(old_name.as_str()))
                                        .map(|(i, _)| i).collect();
                                    (matches.len() == 1).then(|| matches[0])
                                })
                                .unwrap_or(0);
                            let empty = categories.is_empty();
                            self.categories_cache.insert(source, categories);
                            if empty {
                                self.status = tr("此源没有可用的分类入口，请使用搜索。").into();
                            } else {
                                self.list(sources, false, false, ui.ctx());
                            }
                        }
                        Ok(Output::Listing(books, page)) => {
                            if page == 1 && books.is_empty() {
                                self.error = tr("网页已打开，但未匹配到书源规则所需的内容").into();
                            }
                            self.has_more = merge_page(&mut self.books, books, page);
                        }
                        Ok(Output::DetailFailure(book, error)) => {
                            let key = format!("{}\n{}", book.source, book.url);
                            self.selected = Some(book);
                            self.intro_expanded = false;
                            self.view = 3;
                            self.preview = Some(Preview {
                                key,
                                content: None,
                                error,
                                job: None,
                            });
                        }
                        Ok(Output::Detail(book)) => {
                            self.selected = Some(book);
                            self.intro_expanded = false;
                            self.view = 3;
                        }
                        Ok(Output::Added(record, read)) => {
                            let id = record.id.clone();
                            self.add(record);
                            if !read {
                                self.view = 3;
                            }
                            if read {
                                self.read(&id, None, sources, ui.ctx(), true);
                            }
                        }
                        Ok(Output::Body(id, chapter, text, open_tab, layout)) => {
                            if self.closed_readers.contains(&id) {
                                continue;
                            }
                            let mut paragraph = 0;
                            if let Some(record) = self
                                .library
                                .records
                                .iter_mut()
                                .find(|record| record.id == id)
                            {
                                let pos = &mut record.position;
                                let (current, line) =
                                    layout.as_ref().map_or((pos.chapter, pos.paragraph), |l| {
                                        l.logical(pos.chapter, pos.paragraph)
                                    });
                                if current == chapter {
                                    paragraph = line;
                                }
                                (pos.chapter, pos.paragraph) =
                                    layout.as_ref().map_or((chapter, paragraph), |l| {
                                        l.original(chapter, paragraph)
                                    });
                                record.history_hidden = false;
                                record.position.updated_at = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_secs();
                                self.dirty = true;
                            }
                            let paragraphs = paragraphs::parse(&text);
                            let paragraph = paragraph.min(paragraphs.len().saturating_sub(1));
                            if let Some(old) = self.reader.take() {
                                self.readers.insert(old.id.clone(), old);
                            }
                            self.reader = Some(Reader {
                                sample: layout.is_none()
                                    && self
                                        .library
                                        .records
                                        .iter()
                                        .find(|r| r.id == id)
                                        .and_then(|r| r.chapters.get(chapter))
                                        .is_some_and(|ch| public_pages::suspected(ch, &text)),
                                layout,
                                id: id.clone(),
                                chapter,
                                character_count: text
                                    .chars()
                                    .filter(|c| !c.is_whitespace())
                                    .count(),
                                scroll_offset: 0.0,
                                heights: Default::default(),
                                bottom_armed: false,
                                paragraphs,
                                narration: Narrator::default(),
                                restore: Some(paragraph),
                            });
                            self.persist(true);
                            if open_tab
                                && let Some(record) =
                                    self.library.records.iter().find(|record| record.id == id)
                            {
                                if let Err(error) = super::request_reader(
                                    ui.ctx(),
                                    &self.project,
                                    &id,
                                    &record.book.title,
                                ) {
                                    self.error = error;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.transfer.poll();
        self.original_download.poll();
        if self.job.is_some()
            || self.transfer.job.is_some()
            || self.original_download.job.is_some()
            || self.dirty
        {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        self.persist(false);
        self.covers.poll(ui.ctx());
    }
    fn read(
        &mut self,
        id: &str,
        index: Option<usize>,
        sources: &[Value],
        ctx: &egui::Context,
        open_tab: bool,
    ) {
        if self.job.is_some() {
            return;
        }
        let Some(record) = self
            .library
            .records
            .iter()
            .find(|record| record.id == id)
            .cloned()
        else {
            return;
        };
        self.closed_readers.remove(id);
        self.attempted_reader = id.into();
        let opening = index.is_none();
        let layout = self
            .reader
            .as_ref()
            .filter(|r| !opening && r.id == id)
            .and_then(|r| r.layout.clone());
        let target = index;
        let index = index
            .unwrap_or(record.position.chapter)
            .min(record.chapters.len().saturating_sub(1));
        let root = self.root.clone();
        let cached = layout.is_some()
            || library::chapter_path(&root, &record, index).is_ok_and(|path| path.is_file());
        let source = if cached {
            None
        } else {
            match self.source(sources, &record.book.source) {
                Ok(source) => Some(source.clone()),
                Err(error) => {
                    self.error = error;
                    return;
                }
            }
        };
        self.start(ctx, move |_, cancel| {
            let layout = if opening && cached {
                regroup::build(&root, &record, &cancel).map(Arc::new)
            } else {
                layout
            };
            if let Some(layout) = layout {
                let i =
                    target.unwrap_or_else(|| layout.logical(index, record.position.paragraph).0);
                let text = layout.text(&root, &record, i, &cancel)?;
                return Ok(Output::Body(record.id, i, text, open_tab, Some(layout)));
            }
            let text = if cached {
                library::body(&root, &record, index)?
            } else {
                super::script::book(&record.book);
                let text = engine::content(
                    source.as_ref().unwrap(),
                    record.chapters.get(index).ok_or("Invalid chapter")?,
                    record.chapters.get(index + 1).map(|c| c.url.as_str()),
                    &cancel,
                )?;
                if cancel.load(Ordering::Relaxed) {
                    return Err(tr("任务已取消").into());
                }
                library::write(
                    &library::chapter_path(&root, &record, index)?,
                    text.as_bytes(),
                )?;
                text
            };
            Ok(Output::Body(record.id, index, text, open_tab, None))
        });
        if let Some(job) = &mut self.job {
            job.online = !cached;
        }
    }
    fn prepare(&mut self, book: Book, sources: &[Value], read: bool, ctx: &egui::Context) {
        if book.media != 0 {
            self.error = tr("本轮阅读仅支持文本小说，此源类型暂未开放").into();
            return;
        }
        let id = library::id(format!("{}\n{}", book.source, book.url).as_bytes());
        if self.library.records.iter().any(|record| record.id == id
            && (record.local || engine::valid_cached_catalog(&record.book, &record.chapters))) {
            if read {
                self.read(&id, None, sources, ctx, true);
            } else {
                if let Some(record) = self
                    .library
                    .records
                    .iter_mut()
                    .find(|record| record.id == id)
                {
                    record.favorite = true;
                }
                self.dirty = true;
                self.persist(true);
                self.view = 3;
            }
            return;
        }
        let source = match self.source(sources, &book.source) {
            Ok(source) => source.clone(),
            Err(error) => {
                self.error = error;
                return;
            }
        };
        self.start_online(ctx, move |_, cancel| {
            let book = if book.toc_url.is_empty() {
                engine::details(&source, book)?
            } else {
                book
            };
            let (chapters, toc_repeated) = engine::toc(&source, &book, &cancel)?;
            if cancel.load(Ordering::Relaxed) {
                return Err(tr("任务已取消").into());
            }
            Ok(Output::Added(
                Record {
                    id,
                    book,
                    chapters,
                    toc_repeated,
                    favorite: !read,
                    ..Default::default()
                },
                read,
            ))
        });
    }
    pub(super) fn download_settings(&mut self, ui: &mut egui::Ui, project: &Path) {
        self.initialize(project);
        ui.add_enabled_ui(self.library_valid, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("章节下载线程数"));
                let threads = &mut self.library.settings.download_threads;
                if ui.add(egui::DragValue::new(threads).range(1..=8)).changed() {
                    self.transfer.threads.store(*threads, Ordering::Relaxed);
                    self.dirty = true;
                    self.persist(true);
                }
                ui.weak(tr("1–8，默认 4。缓存与导出共用，实际并发受书源限制。"));
            });
        });
    }
    fn download(
        &mut self,
        id: &str,
        destination: Option<PathBuf>,
        sources: &[Value],
        ctx: &egui::Context,
    ) {
        let Some(record) = self
            .library
            .records
            .iter()
            .find(|record| record.id == id)
            .cloned()
        else {
            return;
        };
        let root = self.root.clone();
        if self.transfer.job.is_some() {
            return;
        }
        let source = (!record.local).then(|| self.source(sources, &record.book.source).cloned());
        let online = source.as_ref().is_some_and(Result::is_ok);
        let title = format!(
            "{} · {}",
            record.book.title,
            if destination.is_some() {
                tr("导出 TXT")
            } else {
                tr("缓存全书")
            }
        );
        let threads = Arc::new(AtomicUsize::new(
            self.library.settings.download_threads.clamp(1, 8),
        ));
        let limit = threads.clone();
        let (prompts, prompt_rx) = mpsc::channel();
        let kind = if destination.is_some() {
            "导出 TXT"
        } else {
            "缓存全书"
        };
        let target = destination.clone().unwrap_or_else(|| root.join(&record.id));
        let mut job = background_transfer(
            ctx,
            root.clone(),
            kind,
            record.book.title.clone(),
            target,
            move |sender, cancel| {
                let mut failures = BTreeMap::new();
                let mut completed = 0u64;
                let total = record.chapters.len() as u64;
                let _ = sender.send(Event::Transfer(0, total, 0, false));
                if let Some(source) = source {
                    let (workers, spacing) = chapter_limits(source.as_ref().ok());
                    let concurrency = || limit.load(Ordering::Relaxed).clamp(1, workers);
                    let last_request = std::sync::Mutex::new(None::<Instant>);
                    let mut pending: Vec<usize> = (0..record.chapters.len()).collect();
                    let mut pass = 0usize;
                    loop {
                        if pending.is_empty() {
                            let Some(dest) = destination.as_ref().filter(|_| !failures.is_empty())
                            else {
                                break;
                            };
                            let (reply, decision) = mpsc::channel();
                            let names = failures
                                .keys()
                                .map(|&index: &usize| {
                                    format!("#{} · {}", index + 1, record.chapters[index].title)
                                })
                                .collect();
                            let _ =
                                sender.send(Event::Progress(tr("请在阅读页确认缺失章节").into()));
                            prompts
                                .send(GapPrompt {
                                    names,
                                    destination: dest.clone(),
                                    can_export: completed > 0,
                                    reply,
                                })
                                .map_err(|_| tr("任务已取消").to_owned())?;
                            let action = loop {
                                if cancel.load(Ordering::Relaxed) {
                                    return Err(tr("任务已取消").into());
                                }
                                match decision.recv_timeout(Duration::from_millis(100)) {
                                    Ok(action) => break action,
                                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                                    Err(_) => break GapAction::Cancel,
                                }
                            };
                            match action {
                                GapAction::Retry => pending.extend(failures.keys().copied()),
                                GapAction::Export if completed > 0 => break,
                                _ => {
                                    cancel.store(true, Ordering::Relaxed);
                                    return Err(tr("任务已取消").into());
                                }
                            }
                        }
                        let final_pass = pass > 0;
                        pass += 1;
                        if pass == 2 {
                            let _ = sender.send(Event::Progress(format!(
                                "{} · {}",
                                tr("补下载缺失章节"),
                                pending.len()
                            )));
                            wait_for_chapter(&cancel, Duration::from_secs(2))?;
                        }
                        let work = std::mem::take(&mut pending);
                        let cursor = std::sync::atomic::AtomicUsize::new(0);
                        let stopped = AtomicBool::new(false);
                        let (tx, rx) = mpsc::channel();
                        let process = |index: usize| -> Result<(Result<(), String>, bool), String> {
                            let chapter = &record.chapters[index];
                            let path = library::chapter_path(&root, &record, index)?;
                            if path.is_file()
                                && let Ok(text) = library::body(&root, &record, index)
                            {
                                if public_pages::suspected(chapter, &text) {
                                    if destination.is_some() {
                                        return Ok((Err(tr(public_pages::SAMPLE).into()), false));
                                    }
                                    return Err(format!(
                                        "{} · {}",
                                        chapter.title,
                                        tr(public_pages::SAMPLE)
                                    ));
                                }
                                return Ok((Ok(()), false));
                            }
                            let source = match source.as_ref() {
                                Ok(source) => source,
                                Err(e) if destination.is_some() => {
                                    return Ok((Err(e.clone()), false));
                                }
                                Err(e) => return Err(e.clone()),
                            };
                            let fetch = || {
                                {
                                    let mut last = last_request.lock().unwrap();
                                    if let Some(start) = *last {
                                        wait_for_worker(
                                            &cancel,
                                            &stopped,
                                            spacing
                                                .max(Duration::from_millis(
                                                    500u64.div_ceil(concurrency() as u64),
                                                ))
                                                .saturating_sub(start.elapsed()),
                                        )?;
                                    }
                                    if stopped.load(Ordering::Relaxed)
                                        || cancel.load(Ordering::Relaxed)
                                    {
                                        return Err(tr("任务已取消").into());
                                    }
                                    if path.is_file()
                                        && let Ok(text) = library::body(&root, &record, index)
                                    {
                                        if public_pages::suspected(chapter, &text) {
                                            return Err(tr(public_pages::SAMPLE).to_owned());
                                        }
                                        return Ok(text);
                                    }
                                    *last = Some(Instant::now());
                                }
                                let _ = sender.send(Event::Progress(format!(
                                    "{}#{} · {}",
                                    if final_pass {
                                        tr("补下载缺失章节")
                                    } else {
                                        ""
                                    },
                                    index + 1,
                                    chapter.title
                                )));
                                super::script::book(&record.book);
                                engine::content(
                                    source,
                                    chapter,
                                    record.chapters.get(index + 1).map(|c| c.url.as_str()),
                                    &cancel,
                                )
                            };
                            let text = if final_pass {
                                fetch()
                            } else {
                                fetch_batch_chapter(fetch, |attempt, delay| {
                                    let _ = sender.send(Event::Progress(format!(
                                        "#{} · {} · {} {attempt}/2",
                                        index + 1,
                                        chapter.title,
                                        tr("重试")
                                    )));
                                    wait_for_worker(&cancel, &stopped, delay)
                                })
                            };
                            if cancel.load(Ordering::Relaxed) {
                                return Err(tr("任务已取消").into());
                            }
                            if let Err(error) = &text
                                && public_pages::terminal(error)
                            {
                                if destination.is_some() {
                                    return Ok((Err(error.clone()), false));
                                }
                                return Err(format!("{} · {error}", chapter.title));
                            }
                            let retry = text.is_err();
                            let result = text.and_then(|text| {
                                if path.is_file() && library::body(&root, &record, index).is_ok() {
                                    return Ok(());
                                }
                                library::write(&path, text.as_bytes())
                            });
                            Ok((result, retry))
                        };
                        std::thread::scope(|scope| -> Result<(), String> {
                            let run = |tx: mpsc::Sender<_>, slot: usize| {
                                super::script::worker(root.clone(), cancel.clone());
                                while !stopped.load(Ordering::Relaxed)
                                    && !cancel.load(Ordering::Relaxed)
                                {
                                    if slot >= concurrency() {
                                        if cursor.load(Ordering::Relaxed) >= work.len() {
                                            break;
                                        }
                                        std::thread::sleep(Duration::from_millis(100));
                                        continue;
                                    }
                                    let Some(&index) =
                                        work.get(cursor.fetch_add(1, Ordering::Relaxed))
                                    else {
                                        break;
                                    };
                                    let result = process(index);
                                    if result.is_err() {
                                        stopped.store(true, Ordering::Relaxed);
                                    }
                                    if tx.send((index, result)).is_err() {
                                        break;
                                    }
                                }
                            };
                            for slot in 0..workers.min(work.len()) {
                                let tx = tx.clone();
                                scope.spawn(move || run(tx, slot));
                            }
                            drop(tx);
                            for (index, result) in rx {
                                let (result, retry) = result?;
                                match result {
                                    Ok(()) => {
                                        failures.remove(&index);
                                        completed += 1;
                                    }
                                    Err(error) => {
                                        let message = format!(
                                            "#{} {}: {error}",
                                            index + 1,
                                            record.chapters[index].title
                                        );
                                        let _ = sender.send(Event::Progress(message.clone()));
                                        failures.insert(index, message);
                                        if retry && !final_pass {
                                            pending.push(index);
                                        }
                                    }
                                }
                                let _ = sender.send(Event::Transfer(
                                    completed,
                                    total,
                                    failures.len(),
                                    false,
                                ));
                            }
                            Ok(())
                        })?;
                    }
                }
                if cancel.load(Ordering::Relaxed) {
                    return Err(tr("任务已取消").into());
                }
                if !failures.is_empty() && destination.is_none() {
                    return Err(format!(
                        "{}: {}\n{}",
                        tr("部分章节缓存失败，未导出完整 TXT"),
                        failures.len(),
                        failures
                            .into_values()
                            .take(8)
                            .collect::<Vec<_>>()
                            .join("\n")
                    ));
                }
                if let Some(destination) = destination {
                    let missing: HashSet<usize> = failures.keys().copied().collect();
                    let _ = sender.send(Event::Transfer(
                        total - missing.len() as u64,
                        total,
                        missing.len(),
                        false,
                    ));
                    let _ = sender.send(Event::Progress(tr("正在写入 TXT").into()));
                    if !missing.is_empty() {
                        library::export_available(&root, &record, &destination, &cancel, &missing)?;
                        return Ok(format!(
                            "{} · {} {}\n{}",
                            tr("已导出 TXT"),
                            tr("缺失章节"),
                            missing.len(),
                            destination.display()
                        ));
                    }
                    library::export(&root, &record, &destination, &cancel)?;
                    Ok(format!("{}: {}", tr("已导出 TXT"), destination.display()))
                } else {
                    Ok(tr("全书缓存完成，可离线阅读或导出 TXT").into())
                }
            },
        );
        job.online = online;
        self.transfer = BookTransfer {
            prompts: Some(prompt_rx),
            threads,
            job: Some(job),
            title,
            ..Default::default()
        };
    }
    fn list(&mut self, sources: &[Value], search: bool, aggregate: bool, ctx: &egui::Context) {
        if self.job.is_some() {
            return;
        }
        if search && self.search_page <= 1 && self.query.trim().is_empty() {
            self.status = tr("请输入书名或作者").into();
            return;
        }
        if search && self.search_page <= 1 {
            let query = self.query.trim().to_owned();
            self.library
                .settings
                .search_history
                .retain(|word| word != &query);
            self.library.settings.search_history.insert(0, query);
            self.library.settings.search_history.truncate(50);
            self.dirty = true;
            self.persist(true);
        }
        if !aggregate {
            if let Err(error) = self
                .source(
                    sources,
                    if search && self.search_page > 1 {
                        &self.search_source
                    } else {
                        &self.source
                    },
                )
                .and_then(|source| {
                    if !search
                        && self
                            .categories_cache
                            .get(&self.source)
                            .and_then(|items| items.get(self.category))
                            .is_some_and(|(_, spec)| engine::inferred(spec))
                    {
                        Ok(())
                    } else {
                        engine::listing_support(source, search)
                    }
                })
            {
                self.error = error;
                self.status.clear();
                if search {
                    self.results = Default::default();
                    self.search_more = false;
                    self.view = 5;
                } else {
                    self.books.clear();
                    self.has_more = false;
                }
                return;
            }
        }
        if search {
            if self.search_page <= 1 {
                self.executed_query = self.query.trim().into();
                self.search_source = if aggregate && self.view == 3 {
                    self.selected
                        .as_ref()
                        .map(|b| b.source.clone())
                        .filter(|id| !id.is_empty())
                        .unwrap_or_else(|| self.source.clone())
                } else {
                    self.source.clone()
                };
                self.results = Default::default();
                self.search_reset = true;
            }
            self.search_more = false;
            self.view = 5;
            self.aggregate = aggregate;
        } else {
            self.has_more = false;
            if self.page <= 1 {
                self.books.clear();
                self.reset_scroll = true;
            }
        }
        if search {
            self.error.clear();
            self.status.clear();
            self.results.set_exact(self.library.settings.search_exact);
            self.results.start(
                sources,
                &self.search_source,
                aggregate,
                self.executed_query.clone(),
                self.search_page.max(1),
                ctx,
            );
            return;
        }
        let Ok(source) = self.source(sources, &self.source).cloned() else {
            return;
        };
        let browse_spec = self
            .categories_cache
            .get(&self.source)
            .and_then(|items| items.get(self.category))
            .map(|(name, url)| (name.clone(), url.clone()));
        let page = self.page.max(1);
        self.start_online(ctx, move |_, cancel| {
            let (name, spec) =
                browse_spec.ok_or_else(|| tr("此源未提供可用的静态分类或榜单").to_owned())?;
            match engine::category_listing(&source, &name, &spec, page) {
                Ok(books) => Ok(Output::Listing(books, page)),
                Err(error) => {
                    // Imported navigation can outlive a site's URL layout.
                    // Refresh only once: auto/builtin entries never recurse here.
                    if page == 1 && !engine::inferred(&spec) && !cancel.load(Ordering::Relaxed)
                        && let Ok(categories) = engine::discover_categories(&source)
                        && !categories.is_empty()
                    {
                        return Ok(Output::Categories(engine::field(&source, "bookSourceUrl").to_owned(), categories));
                    }
                    Err(error)
                }
            }
        });
    }
    pub(super) fn navigation(
        &mut self,
        ui: &mut egui::Ui,
        managing: &mut bool,
        stations: &mut bool,
        sources: &[Value],
        external_status: Option<(&str, bool)>,
        external_busy: bool,
    ) {
        if ui
            .selectable_label(!*managing && self.view == 0, tr("发现"))
            .clicked()
        {
            self.view = 0;
            *managing = false;
        }
        if ui
            .selectable_label(!*managing && self.view == 5, tr("搜索"))
            .clicked()
        {
            self.view = 5;
            *managing = false;
        }
        if let Some(book) = &self.selected {
            let title = book.title.clone();
            let title_width = (ui
                .painter()
                .layout_no_wrap(
                    title.clone(),
                    egui::TextStyle::Button.resolve(ui.style()),
                    ui.visuals().text_color(),
                )
                .size()
                .x
                + ui.spacing().button_padding.x * 2.0)
                .min(150.0);
            if ui
                .add_sized(
                    [title_width, ui.spacing().interact_size.y],
                    egui::Button::new(&title)
                        .selected(!*managing && self.view == 3)
                        .truncate(),
                )
                .on_hover_text(&title)
                .clicked()
            {
                self.view = 3;
                *managing = false;
            }
        }
        if ui
            .selectable_label(!*managing && self.view == 1, tr("我的书架"))
            .clicked()
        {
            self.view = 1;
            *managing = false;
        }
        if ui
            .selectable_label(!*managing && self.view == 4, tr("历史记录"))
            .clicked()
        {
            self.view = 4;
            *managing = false;
        }
        if ui
            .selectable_label(*managing && !*stations, tr("设置"))
            .clicked()
        {
            *managing = true;
            *stations = false;
        }
        if ui
            .selectable_label(*managing && *stations, tr("站点管理"))
            .clicked()
        {
            *managing = true;
            *stations = true;
        }
        if ui
            .add_enabled(
                self.job.is_none() && self.library_valid,
                egui::Button::new(tr("导入 TXT")),
            )
            .clicked()
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("TXT", &["txt"])
                .pick_file()
            {
                let root = self.root.clone();
                self.start(ui.ctx(), move |_, _| {
                    Ok(Output::Added(library::import(&root, &path)?, true))
                });
            }
        }
        if let Some(job) = &self.job {
            ui.spinner().on_hover_text(&self.status);
            transfer_label(ui, job);
            if ui.button(tr("取消")).clicked() {
                job.cancel.store(true, Ordering::Relaxed);
            }
        }
        self.transfer.ui(ui);
        self.original_download.ui(ui);
        if external_busy {
            ui.spinner();
        }
        let (text, error) = external_status.unwrap_or_else(|| self.status());
        super::status_badge(ui, text, error);
        if !*managing && matches!(self.view, 0 | 5) {
            ui.add_enabled_ui(self.job.is_none(), |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let submit = ui.button(tr("搜索")).clicked();
                    let site = tr("本站");
                    let all = tr("跨源");
                    let font = egui::TextStyle::Button.resolve(ui.style());
                    let fuzzy = tr("模糊搜索")
                        .trim_end_matches("搜索")
                        .trim_end_matches("搜尋");
                    let precise = tr("精准");
                    let scope_width = [site, all, fuzzy, precise]
                        .into_iter()
                        .map(|label| {
                            ui.painter()
                                .layout_no_wrap(
                                    label.into(),
                                    font.clone(),
                                    ui.visuals().text_color(),
                                )
                                .size()
                                .x
                        })
                        .fold(0.0, f32::max)
                        + ui.spacing().icon_width
                        + 20.0;
                    let width = (ui.available_width()
                        - 2.0 * (scope_width + ui.spacing().item_spacing.x))
                        .clamp(60.0, 320.0);
                    let input =
                        crate::theme::clearable_text(ui, &mut self.query, tr("书名或作者"), width);
                    let mut exact = self.library.settings.search_exact;
                    egui::ComboBox::from_id_salt("reading_search_match")
                        .width(scope_width)
                        .selected_text(if exact { precise } else { fuzzy })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut exact, false, fuzzy);
                            ui.selectable_value(&mut exact, true, precise);
                        });
                    if exact != self.library.settings.search_exact {
                        self.library.settings.search_exact = exact;
                        self.results.set_exact(exact);
                        self.search_reset = true;
                        self.dirty = true;
                        self.persist(true);
                    }
                    let has_site = self.source(sources, &self.source).is_ok();
                    let mut aggregate = !has_site || self.library.settings.search_all_sources;
                    let previous = aggregate;
                    egui::ComboBox::from_id_salt("reading_search_scope")
                        .width(scope_width)
                        .selected_text(if aggregate { all } else { site })
                        .show_ui(ui, |ui| {
                            ui.add_enabled_ui(has_site, |ui| {
                                ui.selectable_value(&mut aggregate, false, site);
                            });
                            ui.selectable_value(&mut aggregate, true, all);
                        });
                    if aggregate != previous {
                        self.library.settings.search_all_sources = aggregate;
                        self.dirty = true;
                        self.persist(true);
                    }
                    let (chosen, clear, remove) = crate::tvbox::search_history_popup(
                        ui,
                        &input,
                        &self.library.settings.search_history,
                    );
                    self.edit_search_history(clear, remove);
                    let picked = chosen.is_some();
                    if let Some(word) = chosen {
                        self.query = word;
                    }
                    if picked
                        || submit
                        || (input.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                    {
                        input.surrender_focus();
                        egui::Popup::close_all(ui.ctx());
                        self.search_page = 1;
                        self.list(sources, true, aggregate, ui.ctx());
                    }
                });
            });
        }
    }
    fn edit_search_history(&mut self, clear: bool, remove: Option<usize>) {
        if clear {
            self.library.settings.search_history.clear();
        } else if let Some(index) = remove {
            self.library.settings.search_history.remove(index);
        } else {
            return;
        }
        self.dirty = true;
        self.persist(true);
    }
    fn initialize(&mut self, project: &Path) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.root = library::root(project);
        self.project = project.to_owned();
        self.show_toc = true;
        match library::load(&self.root) {
            Ok(library) => {
                self.source_filter = library.settings.source_filter.clone();
                self.library = library;
                self.library_valid = true;
            }
            Err(error) => self.error = error,
        }
    }
    fn open_source(&mut self, source: &Value, ctx: &egui::Context) {
        if self.job.is_some() || !self.sources_enabled {
            return;
        }
        let key = engine::field(source, "bookSourceUrl").to_owned();
        self.source = key.clone();
        self.category = 0;
        self.category_filter.clear();
        self.page = 1;
        self.books.clear();
        self.has_more = false;
        self.categories_cache.remove(&key);
        let source = source.clone();
        self.start_online(ctx, move |_, _| {
            Ok(Output::Categories(key, engine::categories(&source)?))
        });
        if self.library.settings.last_source != self.source {
            self.library.settings.last_source.clone_from(&self.source);
            self.library.settings.last_category.clear();
            self.dirty = true;
            self.persist(true);
        }
    }
    pub(super) fn show(&mut self, ui: &mut egui::Ui, project: &Path, sources: &[Value]) {
        self.initialize(project);
        if self.view != 3 {
            self.visited_detail = None;
            self.cancel_preview();
            self.address_job = None;
        }
        self.apply_portable();
        self.poll(ui, sources);

        if !self.library_valid {
            return;
        }
        ui.separator();

        if self.view == 3 {
            if let Some(book) = self.selected.clone() {
                self.details_ui(ui, book, sources);
                return;
            }
            self.view = 0;
        }
        if self.view == 0 {
            // The reader can initialize this workspace first. Resolve the saved
            // URL only on Discover, once the source and job slot are available.
            let saved = &self.library.settings.last_source;
            let available = if self.sources_enabled && !saved.is_empty() {
                self.source(sources, saved).ok()
            } else {
                None
            };
            if let Some(source) = available {
                if self.source.is_empty() {
                    self.open_source(source, ui.ctx());
                }
            } else if !self.source.is_empty() {
                self.source.clear();
                self.books.clear();
                self.has_more = false;
            }
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(self.job.is_none(), |ui| {
                    self.source_picker(ui, sources, available);
                });
                let switchable = engine::supports_route_switch(&self.source);
                let mut route = self.library.settings.source_routes.get(&self.source).copied().filter(|mode| *mode <= 3 && switchable).unwrap_or(0);
                let previous_route = route;
                let labels = [tr("自动"), tr("www 桌面站"), tr("无 www"), tr("m 移动站")];
                ui.add_enabled_ui(!self.source.is_empty() && self.library_valid && switchable, |ui| {
                    egui::ComboBox::from_id_salt("reading_source_route").selected_text(labels[route as usize]).show_ui(ui, |ui| {
                        for (index, label) in labels.iter().enumerate() { ui.selectable_value(&mut route, index as u8, *label); }
                    }).response.on_disabled_hover_text(tr("独立子站仅按配置地址访问，不自动添加 www 或 m"));
                });
                if route != previous_route {
                    if route == 0 { self.library.settings.source_routes.remove(&self.source); }
                    else { self.library.settings.source_routes.insert(self.source.clone(), route); }
                    self.dirty = true; self.persist(true);
                    if self.dirty {
                        route = previous_route;
                        if previous_route == 0 { self.library.settings.source_routes.remove(&self.source); }
                        else { self.library.settings.source_routes.insert(self.source.clone(), previous_route); }
                    } else {
                        if let Some(job) = self.job.take() { job.cancel.store(true, Ordering::Relaxed); }
                        engine::clear_source_navigation(&self.source);
                        if let Ok(source) = self.source(sources, &self.source).cloned() { self.open_source(&source, ui.ctx()); }
                    }
                }
                ui.add_enabled_ui(self.job.is_none(), |ui| {
                    self.category_picker(ui, sources);
                });
                if let Some(url) = engine::site_homepage(&self.source, route) {
                    ui.scope(|ui| {
                        ui.style_mut().url_in_tooltip = true;
                        ui.hyperlink_to(egui::RichText::new(tr("网页浏览")).underline(), url);
                    });
                } else {
                    ui.add_enabled(false, egui::Label::new(tr("网页浏览")));
                }
                let mut allow_expired = self.library.settings.expired_certificate_sources.contains(&self.source);
                if ui.add_enabled(!self.source.is_empty() && self.library_valid,
                    egui::Checkbox::new(&mut allow_expired, tr("允许使用过期证书")))
                    .on_hover_text(tr("仅当前书源生效，仍校验域名、证书链和签名；证书过期仍有连接被冒充的风险。"))
                    .changed()
                {
                    if allow_expired {
                        self.library.settings.expired_certificate_sources.insert(self.source.clone());
                    } else {
                        self.library.settings.expired_certificate_sources.remove(&self.source);
                    }
                    self.dirty = true;
                    self.persist(true);
                    if self.dirty {
                        if allow_expired { self.library.settings.expired_certificate_sources.remove(&self.source); }
                        else { self.library.settings.expired_certificate_sources.insert(self.source.clone()); }
                    } else {
                        if let Some(job) = self.job.take() { job.cancel.store(true, Ordering::Relaxed); }
                        if let Ok(source) = self.source(sources, &self.source).cloned() {
                            self.open_source(&source, ui.ctx());
                        }
                    }
                }
            });
            if sources.is_empty() {
                ui.label(tr("请先在源管理中导入书源，也可以导入本地 TXT 阅读。"));
            }
        }
        if self.view == 5 {
            if self.results.len() == 0 && !self.results.running() {
                self.results.empty_message(ui);
                ui.add_space(8.0);
                let (chosen, clear, remove) = ui
                    .add_enabled_ui(self.job.is_none(), |ui| {
                        crate::tvbox::search_history_ui(ui, &self.library.settings.search_history)
                    })
                    .inner;
                self.edit_search_history(clear, remove);
                if let Some(query) = chosen {
                    self.query = query;
                    self.search_page = 1;
                    self.list(
                        sources,
                        true,
                        self.library.settings.search_all_sources
                            || self.source(sources, &self.source).is_err(),
                        ui.ctx(),
                    );
                }
                return;
            }
        }
        if self.view == 5 {
            let width = (ui.available_width() * 0.4).min(166.);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(width, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(width);
                        if self.results.sidebar(ui) {
                            self.search_reset = true;
                        }
                    },
                );
                ui.separator();
                ui.vertical(|ui| self.grid(ui, &[], sources));
            });
            return;
        }
        let books = if self.view == 4 {
            self.library.history()
        } else if self.view == 1 {
            self.library
                .records
                .iter()
                .rev()
                .filter(|record| record.favorite)
                .map(|record| record.book.clone())
                .collect::<Vec<_>>()
        } else {
            self.books.clone()
        };
        self.grid(ui, &books, sources);
    }
    fn source_picker(&mut self, ui: &mut egui::Ui, sources: &[Value], current: Option<&Value>) {
        let name = current
            .map(|source| engine::field(source, "bookSourceName"))
            .unwrap_or(tr("选择书源"));
        let menu = ui.add_sized(
            [190.0, ui.spacing().interact_size.y],
            egui::Button::new(name).right_text("▾").truncate(),
        );
        let popup = ui.scope_id().with("reading_source_picker");
        if menu.clicked() {
            self.source_filter_focus = true;
            egui::Popup::toggle_id(ui.ctx(), popup);
        }
        let mut selected = None;
        crate::egui_compat::popup_below_widget(
            ui,
            popup,
            &menu,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                let width = (ui.ctx().content_rect().width() - 48.0).clamp(280.0, 720.0);
                ui.set_width(width);
                let input = crate::theme::clearable_text(
                    ui,
                    &mut self.source_filter,
                    tr("搜索站点"),
                    width,
                );
                if input.changed() {
                    self.library.settings.source_filter = self.source_filter.clone();
                    self.dirty = true;
                    self.persist(true);
                }
                if self.source_filter_focus {
                    input.request_focus();
                    self.source_filter_focus = false;
                }
                let filter = self.source_filter.trim().to_lowercase();
                let matched: Vec<_> = sources
                    .iter()
                    .filter(|source| {
                        source["enabled"].as_bool() != Some(false)
                            && source["bookSourceType"].as_u64().unwrap_or(0) == 0
                    })
                    .filter(|source| {
                        filter.is_empty()
                            || format!(
                                "{} {}",
                                engine::field(source, "bookSourceName"),
                                engine::field(source, "bookSourceUrl")
                            )
                            .to_lowercase()
                            .contains(&filter)
                    })
                    .collect();
                let columns = 4;
                let gap = 8.0;
                let cell_width = (width - gap * 3.0) / 4.0;
                let row_height = ui.spacing().interact_size.y;
                // Derive the viewport from the screen, not the popup's previous
                // content size: filtering must not feed a smaller height back
                // into the next frame's virtualized row layout.
                let list_height =
                    (ui.ctx().content_rect().bottom() - menu.rect.bottom() - row_height - 32.0)
                        .clamp(48.0, 360.0);
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt("reading_source_results")
                    .max_height(list_height)
                    .min_scrolled_height(list_height)
                    .auto_shrink([false, false]);
                if input.changed() {
                    scroll = scroll.vertical_scroll_offset(0.0);
                }
                scroll.show_rows(
                    ui,
                    row_height,
                    matched.len().div_ceil(columns),
                    |ui, range| {
                        egui::Grid::new("reading_source_cells")
                            .num_columns(columns)
                            .spacing([gap, ui.spacing().item_spacing.y])
                            .show(ui, |ui| {
                                for index in
                                    range.start * columns..(range.end * columns).min(matched.len())
                                {
                                    let source = matched[index];
                                    let url = engine::field(source, "bookSourceUrl");
                                    let name = engine::field(source, "bookSourceName");
                                    if ui
                                        .add_sized(
                                            [cell_width, row_height],
                                            egui::Button::new(name)
                                                .selected(self.source == url)
                                                .truncate(),
                                        )
                                        .on_hover_text(format!("{name}\n{url}"))
                                        .clicked()
                                    {
                                        selected = Some(source);
                                    }
                                    if (index + 1) % columns == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    },
                );
            },
        );
        if let Some(source) = selected {
            self.open_source(source, ui.ctx());
            egui::Popup::close_id(ui.ctx(), popup);
        }
    }
    fn category_picker(&mut self, ui: &mut egui::Ui, sources: &[Value]) {
        let categories = self
            .categories_cache
            .get(&self.source)
            .cloned()
            .unwrap_or_default();
        let name = categories
            .get(self.category)
            .map(|(name, _)| name.as_str())
            .unwrap_or(tr("无"));
        let address = categories.get(self.category)
            .and_then(|(name, spec)| engine::category_address_for_route(&self.source, name, spec, self.library.settings.source_routes.get(&self.source).copied().unwrap_or(0)))
            .unwrap_or_else(|| tr("尚未解析到分类地址").to_owned());
        let button = ui.add_enabled(
            !categories.is_empty(),
            egui::Button::new(format!("{}: {}", tr("分类"), name))
                .right_text("▾")
                .truncate(),
        ).on_hover_text(&address).on_disabled_hover_text(&address);
        let popup = ui.scope_id().with("reading_category_picker");
        if button.clicked() {
            self.category_filter.clear();
            egui::Popup::toggle_id(ui.ctx(), popup);
        }
        let mut chosen = None;
        crate::egui_compat::popup_below_widget(
            ui,
            popup,
            &button,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_width(
                    560.0_f32
                        .min(ui.ctx().content_rect().width() - 40.0)
                        .max(180.0),
                );
                crate::theme::clearable_text(
                    ui,
                    &mut self.category_filter,
                    tr("筛选"),
                    ui.available_width(),
                );
                let filter = self.category_filter.to_lowercase();
                egui::ScrollArea::vertical()
                    .max_height(340.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (index, (name, spec)) in categories.iter().enumerate() {
                                if !filter.is_empty() && !name.to_lowercase().contains(&filter) {
                                    continue;
                                }
                                let address = engine::category_address_for_route(&self.source, name, spec, self.library.settings.source_routes.get(&self.source).copied().unwrap_or(0))
                                    .unwrap_or_else(|| tr("尚未解析到分类地址").to_owned());
                                if ui.selectable_label(index == self.category, name).on_hover_text(address).clicked() {
                                    chosen = Some(index);
                                }
                            }
                        });
                    });
            },
        );
        if let Some(index) = chosen {
            self.category = index;
            self.page = 1;
            egui::Popup::close_id(ui.ctx(), popup);
            self.list(sources, false, false, ui.ctx());
            if self.library.settings.last_category != categories[index].1 {
                self.library
                    .settings
                    .last_category
                    .clone_from(&categories[index].1);
                self.dirty = true;
                self.persist(true);
            }
        }
    }
    fn cover_texture(&mut self, ctx: &egui::Context, url: &str) -> Option<&egui::TextureHandle> {
        if self.sources_enabled {
            self.covers.get(ctx, url)
        } else {
            self.covers.cached(url)
        }
    }
    fn grid(&mut self, ui: &mut egui::Ui, books: &[Book], sources: &[Value]) {
        let saved_cards = matches!(self.view, 1 | 4);
        let gap = if saved_cards { 8.0 } else { 12.0 };
        let row_gap = if saved_cards { 14.0 } else { 12.0 };
        let available = if saved_cards {
            (ui.available_width() - 18.0).max(48.0)
        } else {
            ui.available_width()
        };
        let columns = if saved_cards {
            ((available / 148.0).floor() as usize).clamp(1, 12)
        } else {
            (((available + gap) / 162.0).floor() as usize).max(1)
        };
        let width = if saved_cards {
            ((available - gap * (columns - 1) as f32) / columns as f32).max(48.0)
        } else {
            ((available - gap * (columns - 1) as f32) / columns as f32).min(190.0)
        };
        let height = width * if saved_cards { 1.5 } else { 1.45 };
        let corner = if saved_cards { 8 } else { 6 };
        ui.spacing_mut().item_spacing = egui::vec2(gap, row_gap);
        let results = &self.results;
        let searching = self.view == 5;
        let loaded = if searching {
            results.len()
        } else {
            books.len()
        };
        let at = |i: usize| {
            if searching {
                results.book(i)
            } else {
                &books[i]
            }
        };
        let rows = loaded.div_ceil(columns);
        let mut selected = None;
        let mut remove = None;
        let mut reached_end = false;
        let footer_height = ui.spacing().interact_size.y;
        let scroll_height = (ui.available_height() - footer_height - row_gap).max(0.0);
        let mut scroll = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(scroll_height);
        if (self.view == 5 && self.search_reset) || (self.view == 0 && self.reset_scroll) {
            scroll = scroll.vertical_scroll_offset(0.0);
            if self.view == 5 {
                self.search_reset = false;
            } else {
                self.reset_scroll = false;
            }
        }
        scroll
            .id_salt(("reading_covers", self.view))
            .show_rows(ui, height, rows, |ui, range| {
                reached_end = rows > 0 && range.end >= rows;
                self.covers.prepare(
                    ui.ctx(),
                    if self.sources_enabled {
                        (range.start * columns..(range.end * columns).min(loaded))
                            .map(|i| at(i).cover.clone())
                            .filter(|url| !url.is_empty())
                            .collect()
                    } else {
                        Vec::new()
                    },
                );
                egui::Grid::new("reading_books")
                    .spacing([gap, row_gap])
                    .show(ui, |ui| {
                        for index in range.start * columns..(range.end * columns).min(loaded) {
                            let book = at(index);
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(width);
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    let response = ui.add_sized(
                                        [width, height],
                                        egui::Button::new("").corner_radius(corner),
                                    );
                                    let rect = response.rect;
                                    if let Some(texture) = if self.sources_enabled {
                                        self.covers.get(ui.ctx(), &book.cover)
                                    } else {
                                        self.covers.cached(&book.cover)
                                    } {
                                        egui::Image::new((texture.id(), texture.size_vec2()))
                                            .uv({
                                                let image = texture.size_vec2();
                                                let scale = (rect.width() / image.x.max(1.0))
                                                    .max(rect.height() / image.y.max(1.0));
                                                egui::Rect::from_center_size(
                                                    egui::pos2(0.5, 0.5),
                                                    rect.size() / (image * scale),
                                                )
                                            })
                                            .corner_radius(corner)
                                            .paint_at(ui, rect);
                                    } else {
                                        ui.painter().rect_filled(
                                            rect,
                                            corner,
                                            ui.visuals().faint_bg_color,
                                        );
                                        let icon = egui::Rect::from_center_size(
                                            rect.center(),
                                            egui::vec2(width * 0.45, width * 0.45),
                                        );
                                        crate::icons::paint(
                                            ui,
                                            crate::icons::Icon::Book,
                                            icon,
                                            ui.visuals().weak_text_color(),
                                        );
                                    }
                                    if saved_cards || self.view == 5 {
                                        let source = if searching {
                                            results.name(&book.source)
                                        } else {
                                            sources
                                                .iter()
                                                .find(|source| {
                                                    engine::field(source, "bookSourceUrl")
                                                        == book.source
                                                })
                                                .map(|source| {
                                                    engine::field(source, "bookSourceName")
                                                })
                                        }
                                        .map(str::trim)
                                        .filter(|name| !name.is_empty())
                                        .unwrap_or(if book.source.is_empty() {
                                            tr(if saved_cards { "本地" } else { "未知" })
                                        } else {
                                            &book.source
                                        });
                                        cover_badge(
                                            ui,
                                            rect.min + egui::vec2(4.0, 4.0),
                                            source,
                                            (width - if saved_cards { 36.0 } else { 8.0 })
                                                .max(20.0),
                                            egui::TextStyle::Body.resolve(ui.style()),
                                        );
                                    }
                                    let mut job = egui::text::LayoutJob::simple(
                                        book.title.clone(),
                                        egui::FontId::proportional(14.0),
                                        egui::Color32::WHITE,
                                        width - 12.0,
                                    );
                                    job.wrap.max_rows = if saved_cards { 3 } else { 2 };
                                    job.halign = egui::Align::Center;
                                    let title = ui.painter().layout_job(job);
                                    let title_rect = egui::Rect::from_min_max(
                                        egui::pos2(
                                            rect.left(),
                                            rect.bottom() - (title.size().y + 8.0).max(28.0),
                                        ),
                                        rect.max,
                                    );
                                    ui.painter().rect_filled(
                                        title_rect,
                                        egui::CornerRadius {
                                            nw: 0,
                                            ne: 0,
                                            sw: corner,
                                            se: corner,
                                        },
                                        egui::Color32::from_black_alpha(170),
                                    );
                                    ui.painter().with_clip_rect(title_rect).galley(
                                        egui::pos2(title_rect.center().x, title_rect.top() + 4.0),
                                        title,
                                        egui::Color32::WHITE,
                                    );
                                    let mut badge_top = title_rect.top() - 26.0;
                                    if !book.author.is_empty() {
                                        cover_badge(
                                            ui,
                                            egui::pos2(rect.left() + 4.0, badge_top),
                                            &book.author,
                                            width - 12.0,
                                            egui::FontId::proportional(13.0),
                                        );
                                        badge_top -= 26.0;
                                    }
                                    if saved_cards {
                                        if let Some(record) =
                                            self.library.records.iter().find(|record| {
                                                record.book.url == book.url
                                                    && record.book.source == book.source
                                                    && record.position.updated_at > 0
                                            })
                                        {
                                            cover_badge(
                                                ui,
                                                egui::pos2(rect.left() + 4.0, badge_top),
                                                &format!(
                                                    "{}/{}",
                                                    record.position.chapter + 1,
                                                    record.chapters.len()
                                                ),
                                                width - 12.0,
                                                egui::FontId::proportional(13.0),
                                            );
                                        }
                                    }
                                    let close = egui::Rect::from_min_size(
                                        egui::pos2(rect.right() - 27.0, rect.top() + 4.0),
                                        egui::vec2(23.0, 23.0),
                                    );
                                    let removable = matches!(self.view, 1 | 4);
                                    let over_close = removable
                                        && ui.input(|input| {
                                            input
                                                .pointer
                                                .interact_pos()
                                                .is_some_and(|position| close.contains(position))
                                        });
                                    if response
                                        .on_hover_text(
                                            [
                                                book.title.trim(),
                                                book.author.trim(),
                                                engine::display_text(&book.intro).trim(),
                                            ]
                                            .into_iter()
                                            .filter(|line| !line.is_empty())
                                            .collect::<Vec<_>>()
                                            .join("\n"),
                                        )
                                        .clicked()
                                        && !over_close
                                    {
                                        selected = Some(book.clone());
                                    }
                                    if removable {
                                        let response = ui.interact(
                                            close,
                                            ui.id().with((
                                                "reading_remove",
                                                self.view,
                                                &book.url,
                                                &book.source,
                                            )),
                                            egui::Sense::click(),
                                        );
                                        ui.painter().circle_filled(
                                            close.center(),
                                            close.width() / 2.0,
                                            if response.hovered() {
                                                egui::Color32::from_rgb(220, 60, 60)
                                            } else {
                                                egui::Color32::from_rgb(190, 45, 45)
                                            },
                                        );
                                        crate::icons::paint(
                                            ui,
                                            crate::icons::Icon::Close,
                                            close.shrink(6.0),
                                            egui::Color32::WHITE,
                                        );
                                        if response
                                            .on_hover_text(tr(if self.view == 1 {
                                                "移出书架"
                                            } else {
                                                "删除历史记录"
                                            }))
                                            .clicked()
                                        {
                                            remove = Some((book.url.clone(), book.source.clone()));
                                        }
                                    }
                                },
                            );
                            if (index + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
        self.covers.prune();
        ui.label(tr("已加载 {0} 本").replace("{0}", &loaded.to_string()));

        if let Some((url, source)) = remove {
            if self.view == 4 {
                self.library.remove_visit(&url, &source);
                self.dirty = true;
                self.persist(true);
            } else if let Some(record) = self
                .library
                .records
                .iter_mut()
                .find(|record| record.book.url == url && record.book.source == source)
            {
                record.favorite = false;
                self.dirty = true;
                self.persist(true);
            }
            selected = None;
        }

        if selected.is_none()
            && matches!(self.view, 0 | 5)
            && reached_end
            && if self.view == 5 {
                self.search_more
            } else {
                self.has_more
            }
            && self.job.is_none()
        {
            if self.view == 5 {
                self.search_page = self.search_page.max(1) + 1;
                self.list(sources, true, self.aggregate, ui.ctx());
            } else {
                self.page = self.page.max(1) + 1;
                self.list(sources, false, false, ui.ctx());
            }
        }
        if let Some(book) = selected {
            if matches!(self.view, 1 | 4) {
                self.selected = Some(book);
                self.intro_expanded = false;
                self.view = 3;
            } else {
                match self.source(sources, &book.source) {
                    Ok(source) => {
                        let source = source.clone();
                        self.start_online(ui.ctx(), move |_, _| {
                            let fallback = book.clone();
                            Ok(match engine::details(&source, book) {
                                Ok(book) => Output::Detail(book),
                                Err(error) => Output::DetailFailure(fallback, error),
                            })
                        });
                    }
                    Err(error) => self.error = error,
                }
            }
        }
    }
    fn start_original_download(
        &mut self,
        ctx: &egui::Context,
        source: Value,
        book: Book,
        file: super::downloads::Address,
    ) {
        if self.original_download.job.is_some() {
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(super::downloads::filename(&book.title, file.extension))
            .add_filter(file.extension.to_uppercase(), &[file.extension])
            .save_file()
        else {
            return;
        };
        let title = format!(
            "{} · {} {}",
            book.title,
            tr("原站下载"),
            file.extension.to_uppercase()
        );
        let mut job = background_transfer(
            ctx,
            self.root.clone(),
            "原站下载",
            format!("{} · {}", book.title, file.extension.to_uppercase()),
            path.clone(),
            move |sender, cancel| {
                let data =
                    super::downloads::fetch(&source, &book, &file, &cancel, &|done, total| {
                        let _ = sender.send(Event::Transfer(done, total, 0, true));
                    })?;
                if cancel.load(Ordering::Relaxed) {
                    return Err(tr("任务已取消").into());
                }
                library::write(&path, &data)?;
                Ok(format!("{}: {}", tr("下载完成"), path.display()))
            },
        );
        job.online = true;
        self.original_download = BookTransfer {
            job: Some(job),
            title,
            status: tr("正在获取下载文件").into(),
            ..Default::default()
        };
    }
    fn details_ui(&mut self, ui: &mut egui::Ui, book: Book, sources: &[Value]) {
        let key = format!("{}\n{}", book.source, book.url);
        if self.visited_detail.as_ref() != Some(&key) {
            self.library.visit(&book);
            self.visited_detail = Some(key.clone());
            self.dirty = true;
            self.persist(true);
        }
        let mode = sources
            .iter()
            .find(|source| engine::field(source, "bookSourceUrl") == book.source)
            .map(engine::download_mode)
            .unwrap_or_default();
        let download_only = mode == engine::DownloadMode::Only;
        if download_only {
            self.preview = None;
        } else if self
            .preview
            .as_ref()
            .is_none_or(|preview| preview.key != key)
        {
            self.begin_preview(&book, sources, ui.ctx(), false);
        }
        self.poll_preview();
        let mut book = book;
        if let Some(content) = self.preview.as_ref().and_then(|p| p.content.as_ref()) {
            if book.author.trim().is_empty() {
                book.author = content.author.clone()
            }
            if book.intro.trim().is_empty() {
                book.intro = content.intro.clone()
            }
        }
        self.resolve_download_address(&book, sources, ui.ctx());
        let metadata_height = if download_only {
            ui.available_height()
        } else {
            (ui.available_height() * 0.52)
                .max(200.0)
                .min((ui.available_height() - 160.0).max(120.0))
        };
        egui::ScrollArea::vertical()
            .id_salt("reading_detail")
            .max_height(metadata_height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let background = ui.painter().add(egui::Shape::Noop);
                let card = egui::Frame::new().inner_margin(20).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    // The backdrop stays dark in both application themes. Keep
                    // ordinary and disabled controls readable on that backdrop.
                    *ui.visuals_mut() = egui::Visuals::dark();
                    ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);
                    ui.horizontal_top(|ui| {
                        let poster_width = (ui.available_width() * 0.20).clamp(110.0, 160.0);
                        let poster_height = poster_width * 1.5;
                        let (bounds, _) = ui.allocate_exact_size(
                            egui::vec2(poster_width, poster_height),
                            egui::Sense::hover(),
                        );
                        ui.painter()
                            .rect_filled(bounds, 8, ui.visuals().faint_bg_color);
                        if let Some(texture) = self.cover_texture(ui.ctx(), &book.cover) {
                            let image = texture.size_vec2();
                            let scale = (bounds.width() / image.x.max(1.0))
                                .max(bounds.height() / image.y.max(1.0));
                            egui::Image::new((texture.id(), image))
                                .uv(egui::Rect::from_center_size(
                                    egui::pos2(0.5, 0.5),
                                    bounds.size() / (image * scale),
                                ))
                                .corner_radius(8)
                                .paint_at(ui, bounds);
                        } else {
                            crate::icons::paint(
                                ui,
                                crate::icons::Icon::Book,
                                egui::Rect::from_center_size(
                                    bounds.center(),
                                    egui::vec2(poster_width * 0.45, poster_width * 0.45),
                                ),
                                ui.visuals().weak_text_color(),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.heading(&book.title);
                            let source_name = sources
                                .iter()
                                .find(|source| {
                                    engine::field(source, "bookSourceUrl") == book.source
                                })
                                .map(|source| engine::field(source, "bookSourceName"))
                                .unwrap_or(if book.source.is_empty() {
                                    tr("本地")
                                } else {
                                    &book.source
                                });
                            ui.label(format!("{}：{}", tr("来源"), source_name))
                                .on_hover_text(&book.source);
                            let mut shown = HashSet::new();
                            for field in [&book.author, &book.kind, &book.latest] {
                                let lines = field
                                    .lines()
                                    .map(str::trim)
                                    .filter(|line| !line.is_empty() && shown.insert(*line))
                                    .collect::<Vec<_>>();
                                if !lines.is_empty() {
                                    ui.label(lines.join("\n"));
                                }
                            }
                            let link_color = ui.visuals().hyperlink_color;
                            let detail_link = |text: &'static str| {
                                egui::RichText::new(text).color(link_color).underline()
                            };
                            crate::tvbox::description_with_toggle(
                                ui,
                                &engine::display_text(&book.intro),
                                &mut self.intro_expanded,
                                detail_link,
                            );
                            let record = self
                                .library
                                .records
                                .iter()
                                .find(|r| r.book.url == book.url && r.book.source == book.source)
                                .cloned();
                            ui.add_enabled_ui(self.job.is_none(), |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    if download_only {
                                        ui.strong(tr("仅提供下载"));
                                    } else {
                                        let resume = record.as_ref().and_then(|r| {
                                            resume_chapter(r)
                                                .map(|(n, title)| (n, r.chapters.len(), title))
                                        });
                                        let label = match resume {
                                            Some((n, total, _)) => {
                                                format!("{}  {n}/{total}", tr("继续阅读"))
                                            }
                                            None => tr("开始阅读").to_owned(),
                                        };
                                        let mut read_button = crate::tvbox::detail_action(
                                            ui,
                                            &label,
                                            crate::tvbox::DetailAction::Play,
                                        );
                                        if let Some((_, _, title)) = resume {
                                            read_button = read_button.on_hover_text(title);
                                        }
                                        if read_button.clicked() {
                                            if let Some(record) = &record {
                                                self.read(
                                                    &record.id,
                                                    None,
                                                    sources,
                                                    ui.ctx(),
                                                    true,
                                                );
                                            } else {
                                                self.prepare(book.clone(), sources, true, ui.ctx());
                                            }
                                        }
                                        let favorite = record.as_ref().is_some_and(|r| r.favorite);
                                        if crate::tvbox::detail_action(
                                            ui,
                                            tr(if favorite {
                                                "已加入书架"
                                            } else {
                                                "加入书架"
                                            }),
                                            crate::tvbox::DetailAction::Favorite(favorite),
                                        )
                                        .clicked()
                                            && !favorite
                                        {
                                            self.prepare(book.clone(), sources, false, ui.ctx());
                                        }
                                    }
                                    if crate::tvbox::detail_action(
                                        ui,
                                        tr("跨站搜索"),
                                        crate::tvbox::DetailAction::Search,
                                    )
                                    .clicked()
                                    {
                                        self.query = book.title.clone();
                                        self.search_page = 1;
                                        self.list(sources, true, true, ui.ctx());
                                    }
                                });
                            });
                            ui.add_enabled_ui(self.job.is_none(), |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    if let Some(record) = record.as_ref().filter(|_| !download_only)
                                    {
                                        ui.label(format!(
                                            "{}: {}",
                                            tr("章节"),
                                            record.chapters.len()
                                        ));
                                        if record.toc_repeated {
                                            ui.colored_label(
                                                ui.visuals().warn_fg_color,
                                                tr("目录分页重复，章节可能不全"),
                                            );
                                        }
                                        if public_pages::fan_book(&book.url) {
                                            ui.hyperlink_to(tr("官网阅读"), &book.url);
                                            ui.menu_button(tr("目录"), |ui| {
                                                egui::ScrollArea::vertical()
                                                    .max_height(350.0)
                                                    .show_rows(
                                                        ui,
                                                        22.0,
                                                        record.chapters.len(),
                                                        |ui, range| {
                                                            for i in range {
                                                                let c = &record.chapters[i];
                                                                if public_pages::fan_chapter(&c.url)
                                                                {
                                                                    ui.hyperlink_to(
                                                                        format!(
                                                                            "{}{}",
                                                                            if c.locked {
                                                                                "🔒 "
                                                                            } else {
                                                                                ""
                                                                            },
                                                                            c.title
                                                                        ),
                                                                        &c.url,
                                                                    );
                                                                }
                                                            }
                                                        },
                                                    );
                                            });
                                        }
                                    }
                                    let download_key = format!("{}\n{}", book.source, book.url);
                                    let address =
                                        self.download_addresses.get(&download_key).cloned();
                                    let enabled = self.sources_enabled
                                        && sources.iter().any(|source| {
                                            engine::field(source, "bookSourceUrl") == book.source
                                        });
                                    if mode != engine::DownloadMode::Detect {
                                        if enabled && address.is_none() {
                                            ui.spinner();
                                            ui.label(tr("正在解析下载地址"));
                                        }
                                        if let Some(Err(error)) = &address {
                                            if ui
                                                .add_enabled(enabled, egui::Button::new(tr("重试")))
                                                .on_hover_text(error)
                                                .clicked()
                                            {
                                                self.download_addresses.remove(&download_key);
                                            }
                                        }
                                    }
                                    if let Some(Ok(files)) = address {
                                        let mut counts = std::collections::HashMap::new();
                                        for file in &files {
                                            counts.entry(file.extension).or_insert((0, 0)).0 += 1;
                                        }
                                        for file in files {
                                            let mut label = format!(
                                                "{} {}",
                                                tr("原站下载"),
                                                file.extension.to_uppercase()
                                            );
                                            if let Some((total, index)) =
                                                counts.get_mut(file.extension)
                                                && *total > 1
                                            {
                                                *index += 1;
                                                label.push_str(&format!(" · {index}"));
                                            }
                                            let tooltip = download_tooltip(&file.url);
                                            let download = ui
                                                .add_enabled(
                                                    enabled && self.original_download.job.is_none(),
                                                    egui::Button::new(label),
                                                )
                                                .on_hover_text(&tooltip);
                                            let copy = ui
                                                .add_enabled(
                                                    enabled,
                                                    egui::Button::new(tr("拷贝地址")),
                                                )
                                                .on_hover_text(&tooltip);
                                            if download.clicked() {
                                                match self.source(sources, &book.source).cloned() {
                                                    Ok(source) => {
                                                        self.start_original_download(
                                                            ui.ctx(),
                                                            source,
                                                            book.clone(),
                                                            file,
                                                        );
                                                    }
                                                    Err(error) => self.error = error,
                                                }
                                            } else if copy.clicked() {
                                                ui.ctx().copy_text(file.url);
                                                self.status = tr("已拷贝下载地址").into();
                                            }
                                        }
                                    }
                                    if let Some(record) = record
                                        .as_ref()
                                        .filter(|record| !download_only && !record.local)
                                    {
                                        if ui
                                            .add_enabled(
                                                self.transfer.job.is_none(),
                                                egui::Button::new(tr("缓存全书")),
                                            )
                                            .clicked()
                                        {
                                            self.download(&record.id, None, sources, ui.ctx());
                                        }
                                        if record.book.media == 0
                                            && ui
                                                .add_enabled(
                                                    self.transfer.job.is_none(),
                                                    egui::Button::new(tr("导出 TXT")),
                                                )
                                                .clicked()
                                        {
                                            if let Some(path) = rfd::FileDialog::new()
                                                .set_file_name(super::downloads::filename(
                                                    &book.title,
                                                    "txt",
                                                ))
                                                .add_filter("TXT", &["txt"])
                                                .save_file()
                                            {
                                                self.download(
                                                    &record.id,
                                                    Some(path),
                                                    sources,
                                                    ui.ctx(),
                                                );
                                            }
                                        }
                                    }
                                    if let Some(record) = record.as_ref().filter(|_| !download_only)
                                    {
                                        if record.favorite && ui.button(tr("移出书架")).clicked()
                                        {
                                            if let Some(saved) = self
                                                .library
                                                .records
                                                .iter_mut()
                                                .find(|saved| saved.id == record.id)
                                            {
                                                saved.favorite = false;
                                            }
                                            self.dirty = true;
                                            self.persist(true);
                                        }
                                        if ui
                                            .add_enabled(
                                                self.root.join("library.json").is_file(),
                                                egui::Button::new(tr("打开缓存目录")),
                                            )
                                            .clicked()
                                        {
                                            if let Err(error) = crate::asset_viewer::reveal_file(
                                                &self.root.join("library.json"),
                                            ) {
                                                self.error = error.to_string();
                                            }
                                        }
                                    }
                                    if !record.as_ref().is_some_and(|r| r.local)
                                        && let Some(url) = reqwest::Url::parse(if book.fetched_url.is_empty() { &book.url } else { &book.fetched_url }).ok()
                                            .filter(|url| matches!(url.scheme(), "http" | "https"))
                                    {
                                        ui.scope(|ui| {
                                            ui.style_mut().url_in_tooltip = false;
                                            let address = if book.fetched_url.is_empty() {
                                                format!("{}\n{}", tr("原始书籍链接（尚无实际获取地址）"), url)
                                            } else { url.to_string() };
                                            ui.hyperlink_to(detail_link(tr("网页浏览")), url).on_hover_text(address);
                                        });
                                    }
                                });
                            });
                        });
                    });
                });
                let rect = card.response.rect;
                let mut shapes = vec![egui::Shape::rect_filled(
                    rect,
                    8,
                    egui::Color32::from_rgb(30, 31, 39),
                )];
                if self.sources_enabled {
                    if let Some(texture) = self.covers.backdrop(ui.ctx(), &book.cover) {
                        let image = texture.size_vec2();
                        let scale =
                            (rect.width() / image.x.max(1.0)).max(rect.height() / image.y.max(1.0));
                        let uv = egui::Rect::from_center_size(
                            egui::pos2(0.5, 0.5),
                            rect.size() / (image * scale),
                        );
                        shapes.push(
                            egui::epaint::RectShape::filled(rect, 8, egui::Color32::WHITE)
                                .with_texture(texture.id(), uv)
                                .into(),
                        );
                    }
                }
                shapes.push(egui::Shape::rect_filled(
                    rect,
                    8,
                    egui::Color32::from_black_alpha(180),
                ));
                ui.painter().set(background, egui::Shape::Vec(shapes));
            });
        if self.view == 3 && !download_only {
            ui.add_space(8.0);
            self.preview_ui(ui, &book, sources);
        }
    }
    pub(super) fn close_reader(&mut self, id: &str) {
        self.closed_readers.insert(id.into());
        if self.attempted_reader == id {
            self.attempted_reader.clear();
        }
        self.readers.remove(id);
        if self.reader.as_ref().is_some_and(|reader| reader.id == id) {
            self.next_narration = None;
            self.reader = None;
        }
        self.persist(true);
    }
    pub(super) fn pause_narration(&mut self) {
        self.next_narration = None;
        if let Some(reader) = &mut self.reader {
            reader.narration.on_tab_hidden();
        }
    }
    pub(super) fn status(&self) -> (&str, bool) {
        if !self.error.is_empty() {
            (&self.error, true)
        } else if self.job.is_none() {
            (&self.status, false)
        } else {
            ("", false)
        }
    }
    pub(super) fn show_reader(
        &mut self,
        ui: &mut egui::Ui,
        project: &Path,
        id: &str,
        external_error: &str,
        sources: &[Value],
    ) {
        self.reader_external_error = external_error.to_owned();
        let mut content = super::content_area(ui);
        self.show_reader_body(&mut content, project, id, sources);
    }

    fn show_reader_body(&mut self, ui: &mut egui::Ui, project: &Path, id: &str, sources: &[Value]) {
        self.initialize(project);
        self.poll(ui, sources);
        if !self.library_valid {
            return;
        }
        if !self.library.records.iter().any(|record| record.id == id) {
            ui.label(tr("书架中找不到这本书，请重新加入书架。"));
            return;
        }
        if !self.reader.as_ref().is_some_and(|reader| reader.id == id) {
            if let Some(old) = self.reader.take() {
                self.readers.insert(old.id.clone(), old);
            }
            self.reader = self.readers.remove(id);
            if self.reader.is_none() && self.job.is_none() && self.attempted_reader != id {
                self.read(id, None, sources, ui.ctx(), false);
            }
        }
        if !self.reader.as_ref().is_some_and(|reader| reader.id == id) {
            ui.horizontal(|ui| {
                if let Some(job) = &self.job {
                    ui.spinner().on_hover_text(&self.status);
                    transfer_label(ui, job);
                    if ui.button(tr("取消")).clicked() {
                        job.cancel.store(true, Ordering::Relaxed);
                    }
                }
                self.transfer.ui(ui);
                self.original_download.ui(ui);
                let (text, error) = if !self.reader_external_error.is_empty() {
                    (self.reader_external_error.as_str(), true)
                } else {
                    self.status()
                };
                super::status_badge(ui, text, error);
            });
        }
        if self.reader.as_ref().is_some_and(|reader| reader.id == id) {
            self.reader_ui(ui, sources);
        } else if self.job.is_none() {
            if ui.button(tr("重试")).clicked() {
                self.attempted_reader.clear();
            }
        }
    }
    fn reader_ui(&mut self, ui: &mut egui::Ui, sources: &[Value]) {
        let Some(reader) = &mut self.reader else {
            return;
        };
        let id = reader.id.clone();
        let index = reader.chapter;
        let Some(record) = self.library.records.iter().find(|r| r.id == id) else {
            self.view = 1;
            return;
        };
        let layout = reader.layout.as_deref();
        let count = layout.map_or(record.chapters.len(), |l| l.len());
        let chapter_title =
            |i: usize| layout.map_or_else(|| record.chapters[i].title.as_str(), |l| l.title(i));
        let saved_line = layout.map_or(record.position.paragraph, |l| {
            l.logical(record.position.chapter, record.position.paragraph)
                .1
        });
        let mut target = None;
        let mut settings_changed = false;
        if self.job.is_none()
            && self
                .next_narration
                .take()
                .is_some_and(|(book, chapter)| book == id && chapter == index)
        {
            reader
                .narration
                .start(ui.ctx(), &reader.paragraphs, 0, &mut self.library.settings);
        }
        let finished = reader.narration.poll();
        let narration_finished =
            finished && self.library.settings.auto_next && index + 1 < count && self.job.is_none();
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.show_toc, tr("目录"));
            ui.label(&record.book.title);
            ui.label(tr("字号"));
            settings_changed |= ui
                .add(
                    egui::DragValue::new(&mut self.library.settings.font)
                        .range(12.0..=40.0)
                        .speed(0.5)
                        .fixed_decimals(1),
                )
                .changed();
            ui.label(tr("段落间距"));
            settings_changed |= ui
                .add(
                    egui::DragValue::new(&mut self.library.settings.spacing)
                        .range(0.0..=32.0)
                        .speed(0.5)
                        .fixed_decimals(1),
                )
                .changed();
            let mut background = self.library.settings.background.to_string();
            if crate::theme::small_selector(
                ui,
                &mut background,
                [("0", "默认"), ("1", "护眼"), ("2", "夜间")],
            ) {
                self.library.settings.background = background.parse().unwrap_or(0);
                settings_changed = true;
            }
            if ui
                .checkbox(&mut self.library.settings.auto_scroll, tr("自动滚动"))
                .changed()
            {
                settings_changed = true;
                if self.library.settings.auto_scroll {
                    reader.narration.pause(false);
                }
            }
            settings_changed |= ui
                .add(
                    egui::DragValue::new(&mut self.library.settings.scroll_speed)
                        .range(5.0..=200.0)
                        .speed(1.0)
                        .suffix(tr(" 像素/秒")),
                )
                .changed();
            settings_changed |= ui
                .checkbox(&mut self.library.settings.auto_next, tr("自动下一章"))
                .changed();
            self.dirty |= reader.narration.controls(
                ui,
                &reader.paragraphs,
                saved_line,
                &mut self.library.settings,
                self.job.is_some() || narration_finished,
            );
            if let Some(job) = &self.job {
                ui.spinner().on_hover_text(&self.status);
                transfer_label(ui, job);
                if ui.button(tr("取消")).clicked() {
                    job.cancel.store(true, Ordering::Relaxed);
                }
            }
            self.transfer.ui(ui);
            self.original_download.ui(ui);
            if reader.sample {
                ui.hyperlink_to(tr("官网阅读"), &record.chapters[index].url)
                    .on_hover_text(tr(public_pages::SAMPLE));
            }
            let (text, error) = if !reader.narration.error.is_empty() {
                (reader.narration.error.as_str(), true)
            } else if !self.reader_external_error.is_empty() {
                (self.reader_external_error.as_str(), true)
            } else if !self.error.is_empty() {
                (self.error.as_str(), true)
            } else if reader.sample {
                (tr(public_pages::SAMPLE), false)
            } else if self.job.is_none() {
                (self.status.as_str(), false)
            } else {
                ("", false)
            };
            super::status_badge(ui, text, error);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                chapter_buttons(ui, index, count, self.job.is_none(), &mut target);
            });
        });
        if settings_changed {
            reader.restore = Some(saved_line);
            self.dirty = true;
        }
        let settings = self.library.settings.clone();
        let speaking = reader.narration.active();
        let highlight = reader.narration.highlight();
        let mut toc_width = settings.toc_width;
        let mut position = None;
        let mut chapter_progress = 0.0_f32;
        let body_height = (ui.available_height() - ui.spacing().interact_size.y - 8.0).max(40.0);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), body_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_height(body_height);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.spacing_mut().scroll.floating = false;
                    ui.spacing_mut().scroll.bar_outer_margin = 0.0;
                    if self.show_toc {
                        let maximum = (ui.available_width() - 180.0).clamp(120.0, 500.0);
                        let width = toc_width.clamp(120.0, maximum);
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, ui.available_height()),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(width);
                                egui::ScrollArea::vertical()
                                    .id_salt(("reading_toc", &id))
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                                    )
                                    .auto_shrink([false, false])
                                    .show_rows(ui, 22.0, count, |ui, range| {
                                        for chapter in range {
                                            let title = chapter_title(chapter);
                                            let locked =
                                                layout.is_none() && record.chapters[chapter].locked;
                                            let marked;
                                            let label = if locked {
                                                marked = format!("🔒 {title}");
                                                marked.as_str()
                                            } else {
                                                title
                                            };
                                            if ui
                                                .add_enabled_ui(self.job.is_none(), |ui| {
                                                    ui.add_sized(
                                                        [ui.available_width(), 22.0],
                                                        egui::Button::new((
                                                            label,
                                                            egui::Atom::grow(),
                                                        ))
                                                        .gap(0.0)
                                                        .selected(chapter == index)
                                                        .truncate(),
                                                    )
                                                })
                                                .inner
                                                .on_hover_text(title)
                                                .clicked()
                                            {
                                                target = Some(chapter);
                                            }
                                        }
                                    });
                            },
                        );
                        let (handle, response) = ui.allocate_exact_size(
                            egui::vec2(5.0, ui.available_height()),
                            egui::Sense::drag(),
                        );
                        let response = response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                        ui.painter().vline(
                            handle.center().x,
                            handle.y_range(),
                            ui.visuals().widgets.noninteractive.bg_stroke,
                        );
                        if response.dragged() {
                            toc_width = (width + response.drag_delta().x).clamp(120.0, maximum);
                            reader.restore = Some(saved_line);
                        }
                    }
                    let (background, foreground) = match settings.background {
                        1 => (
                            egui::Color32::from_rgb(226, 235, 214),
                            egui::Color32::from_rgb(42, 49, 38),
                        ),
                        2 => (
                            egui::Color32::from_rgb(25, 28, 32),
                            egui::Color32::from_rgb(205, 205, 199),
                        ),
                        _ => (ui.visuals().panel_fill, ui.visuals().text_color()),
                    };
                    egui::Frame::new().fill(background).show(ui, |ui| {
                        ui.set_min_width(ui.available_width().max(100.0));
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            let restoring = reader.restore.is_some();
                            let scroll = egui::ScrollArea::vertical();
                            let scroll = if settings.auto_scroll && !restoring && self.job.is_none()
                            {
                                let elapsed = ui.ctx().input(|i| i.stable_dt).clamp(0.0, 0.1);
                                scroll.vertical_scroll_offset(
                                    reader.scroll_offset + settings.scroll_speed * elapsed,
                                )
                            } else {
                                scroll
                            };
                            let body_scroll = scroll
                                .id_salt(("reading_body", &id, index))
                                .auto_shrink([false, false])
                                .scroll_bar_visibility(
                                    egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                                )
                                .show(ui, |ui| {
                                    egui::Frame::new().inner_margin(18).show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        position = paragraphs::show_cached(
                                            ui,
                                            chapter_title(index),
                                            &reader.paragraphs,
                                            &settings,
                                            foreground,
                                            reader.restore,
                                            highlight,
                                            &mut reader.heights,
                                        );
                                        if let Some((sentence, _)) = highlight {
                                            position = Some(sentence.paragraph);
                                        }
                                    });
                                });
                            let maximum = (body_scroll.content_size.y
                                - body_scroll.inner_rect.height())
                            .max(0.0);
                            chapter_progress = if maximum > 0.0 {
                                (body_scroll.state.offset().y / maximum).clamp(0.0, 1.0)
                            } else {
                                1.0
                            };
                            if !restoring && reader.scroll_offset != body_scroll.state.offset().y {
                                self.last_scroll = Some(Instant::now());
                                ui.ctx().request_repaint_after(Duration::from_millis(410));
                            }
                            reader.scroll_offset = body_scroll.state.offset().y;
                            let at_bottom = maximum > 0.5 && reader.scroll_offset >= maximum - 0.5;
                            if reached_bottom(
                                &mut reader.bottom_armed,
                                at_bottom,
                                maximum > 0.5,
                                restoring,
                                settings.auto_next && !speaking && !finished,
                            ) && self.job.is_none()
                                && target.is_none()
                                && index + 1 < count
                            {
                                target = Some(index + 1);
                            }
                            if settings.auto_scroll
                                && !at_bottom
                                && maximum > 0.5
                                && self.job.is_none()
                            {
                                ui.ctx().request_repaint();
                            }
                        });
                    });
                });
            },
        );
        ui.horizontal(|ui| {
            let height = ui.spacing().interact_size.y;
            let total_width = if self.show_toc {
                toc_width + 13.0
            } else {
                100.0
            };
            ui.add_sized(
                [total_width.min(ui.available_width() * 0.4), height],
                egui::Label::new(tr("共 {0} 章").replace("{0}", &count.to_string())).truncate(),
            );
            ui.label(format!("{}：{}", tr("章节字数"), reader.character_count))
                .on_hover_text(tr("按已加载正文统计，包含标点，不计空白。"));
            let progress =
                ((index as f32 + chapter_progress) / count.max(1) as f32 * 100.0).clamp(0.0, 100.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                chapter_buttons(ui, index, count, self.job.is_none(), &mut target);
                ui.add_sized(
                    [ui.available_width().max(1.0), height],
                    egui::Label::new(format!("{}：{progress:.0}%", tr("总体进度"))).truncate(),
                )
                .on_hover_text(tr("按章节位置与当前章内滚动比例估算。"));
            });
        });
        if toc_width != self.library.settings.toc_width {
            self.library.settings.toc_width = toc_width;
            self.dirty = true;
        }
        if reader.restore.take().is_none() {
            if let Some(paragraph) = position {
                if let Some(record) = self.library.records.iter_mut().find(|r| r.id == id) {
                    let raw = layout.map_or((index, paragraph), |l| l.original(index, paragraph));
                    if (record.position.chapter, record.position.paragraph) != raw {
                        (record.position.chapter, record.position.paragraph) = raw;
                        record.position.updated_at = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();
                        self.dirty = true;
                    }
                }
            }
        }
        let continue_reading = target.is_none() && narration_finished;
        if continue_reading {
            target = Some(index + 1);
        }
        if let Some(target) = target {
            reader.narration = Narrator::default();
            self.persist(true);
            self.read(&id, Some(target), sources, ui.ctx(), false);
            if continue_reading && self.job.is_some() {
                self.next_narration = Some((id, target));
            }
        }
    }
}

#[cfg(test)]
mod pagination_tests {
    #[test]
    fn readable_download_path_preserves_url_syntax() {
        assert_eq!(
            super::download_tooltip(
                "http://down.gashuw.net/txt/306446/%E7%AC%AC%E4%B9%9D%E7%89%B9%E5%8C%BA.txt"
            ),
            "http://down.gashuw.net/txt/306446/第九特区.txt"
        );
        assert_eq!(
            super::download_tooltip("https://a/%ff%2F%e4%b9%9d.rar?key=%E4%B9%9D+%20"),
            "https://a/%ff%2F九.rar?key=九+%20"
        );
        assert_eq!(
            super::download_tooltip(
                "http://down.ibiquw.org/modules/article/packdown.php?id=103883&type=txt&fname=%E7%AC%AC%E4%B9%9D%E7%89%B9%E5%8C%BA&sig=a%26b%3D#%E4%B9%9D"
            ),
            "http://down.ibiquw.org/modules/article/packdown.php?id=103883&type=txt&fname=第九特区&sig=a%26b%3D#%E4%B9%9D"
        );
    }
    use super::*;
    #[test]
    fn refreshed_preview_catalog_preserves_progress_and_rejects_shorter_lists() {
        let chapter = |url: &str| engine::Chapter { url:url.into(), ..Default::default() };
        let mut old = Record { id:"same".into(), chapters:vec![chapter("a"), chapter("b")], ..Default::default() };
        old.position.chapter = 1;
        old.position.paragraph = 7;
        old.position.updated_at = 123;
        old.favorite = false;
        old.history_hidden = true;
        let mut new = old.clone();
        new.chapters.insert(0, chapter("intro"));
        let updated = refreshed_preview_catalog(&old, new).unwrap();
        assert_eq!(updated.position.chapter, 2);
        assert_eq!(updated.position.paragraph, 7);
        assert!(!updated.favorite && updated.history_hidden);
        let mut short = old.clone(); short.chapters.pop();
        assert!(refreshed_preview_catalog(&old, short).is_none());
        let mut unrelated = old.clone(); unrelated.chapters = vec![chapter("x"), chapter("y")];
        assert!(refreshed_preview_catalog(&old, unrelated).is_none());
    }
    #[test]
    fn detail_progress_distinguishes_preview_from_reading() {
        let mut record = Record {
            chapters: (1..=121)
                .map(|i| engine::Chapter {
                    title: format!("第{i}章"),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        assert_eq!(resume_chapter(&record), None);
        record.position.updated_at = 1;
        assert_eq!(resume_chapter(&record), Some((1, "第1章")));
        record.position.chapter = 7;
        assert_eq!(resume_chapter(&record), Some((8, "第8章")));
        record.position.chapter = usize::MAX;
        assert_eq!(resume_chapter(&record), Some((121, "第121章")));
    }
    #[test]
    fn batch_retries_only_until_success() {
        let mut results = [Err("timeout".into()), Ok("正文".into())].into_iter();
        let text = fetch_batch_chapter(
            || results.next().unwrap(),
            |n, delay| {
                assert_eq!((n, delay), (1, Duration::from_secs(2)));
                Ok(())
            },
        );
        assert_eq!(text.unwrap(), "正文");
    }

    #[test]
    fn batch_limits_retries_and_honors_cancellation() {
        let mut calls = 0;
        let mut fetch = || {
            calls += 1;
            Err(format!("failure {calls}"))
        };
        let result = fetch_batch_chapter(&mut fetch, |_, _| Ok(()));
        assert_eq!(result.unwrap_err(), "failure 3");
        let cancel = AtomicBool::new(true);
        let result = fetch_batch_chapter(fetch, |_, delay| wait_for_chapter(&cancel, delay));
        assert!(result.is_err());
        assert_eq!(calls, 4);
    }

    fn test_workspace() -> Workspace {
        let root = std::env::temp_dir().join(format!(
            "reading-progress-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut workspace = Workspace::default();
        workspace.root = root;
        workspace.library_valid = true;
        workspace
    }
    fn cleanup(workspace: &Workspace) {
        let _ = std::fs::remove_file(workspace.root.join("library.json"));
        let _ = std::fs::remove_dir(&workspace.root);
    }
    #[test]
    fn cancelled_export_reopens_and_retries_only_remaining_gaps() {
        fn wait(transfer: &mut BookTransfer) {
            let deadline = Instant::now() + Duration::from_secs(8);
            while transfer.job.is_some() && transfer.prompt.is_none() {
                transfer.poll();
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let mut ws = test_workspace();
        let ctx = egui::Context::default();
        let id = library::id(b"resume-missing");
        let record = Record {
            id: id.clone(),
            chapters: (1..=4)
                .map(|i| engine::Chapter {
                    title: format!("chapter {i}"),
                    url: format!("https://example.invalid/{i}"),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        let paths: Vec<_> = (0..4)
            .map(|i| library::chapter_path(&ws.root, &record, i).unwrap())
            .collect();
        library::write(&paths[0], b"first body").unwrap();
        library::write(&paths[3], b"last body").unwrap();
        let dest = ws.root.join("book.txt");
        std::fs::write(&dest, b"original").unwrap();
        ws.library.records.push(record);
        ws.library.settings.download_threads = 2;
        library::save(&ws.root, &ws.library).unwrap();
        ws.download(&id, Some(dest.clone()), &[], &ctx);
        wait(&mut ws.transfer);
        let prompt = ws.transfer.prompt.take().unwrap();
        assert_eq!(prompt.names.len(), 2);
        prompt.reply.send(GapAction::Cancel).unwrap();
        wait(&mut ws.transfer);
        assert_eq!(std::fs::read(&dest).unwrap(), b"original");
        let root = ws.root.clone();
        drop(ws);
        let mut ws = Workspace::default();
        ws.root = root;
        ws.library = library::load(&ws.root).unwrap();
        assert_eq!(ws.library.settings.download_threads, 2);
        ws.download(&id, Some(dest.clone()), &[], &ctx);
        wait(&mut ws.transfer);
        library::write(&paths[1], b"second body").unwrap();
        ws.transfer
            .prompt
            .take()
            .unwrap()
            .reply
            .send(GapAction::Retry)
            .unwrap();
        wait(&mut ws.transfer);
        let prompt = ws.transfer.prompt.take().unwrap();
        assert_eq!(prompt.names, ["#3 · chapter 3"]);
        assert_eq!(std::fs::read(&dest).unwrap(), b"original");
        prompt.reply.send(GapAction::Export).unwrap();
        wait(&mut ws.transfer);
        let text = std::fs::read_to_string(&dest).unwrap();
        assert!(!text.contains("chapter 3"));
        assert_eq!(text.matches("first body").count(), 1);
        assert!(text.find("first body").unwrap() < text.find("second body").unwrap());
        assert!(text.find("second body").unwrap() < text.find("last body").unwrap());
        std::fs::remove_file(dest).unwrap();
        for p in &paths {
            if p.exists() {
                std::fs::remove_file(p).unwrap();
            }
        }
        std::fs::remove_dir(paths[0].parent().unwrap()).unwrap();
        cleanup(&ws);
    }
    #[test]
    fn chapter_download_limits() {
        assert_eq!(chapter_limits(None), (8, Duration::ZERO));
        assert_eq!(library::Settings::default().download_threads, 4);
        assert_eq!(
            chapter_limits(Some(&serde_json::json!({"concurrentRate":"1/1500"}))),
            (1, Duration::from_millis(1500))
        );
        assert_eq!(
            chapter_limits(Some(&serde_json::json!({"concurrentRate":"2/1000"}))),
            (2, Duration::from_millis(500))
        );
    }
    #[test]
    fn final_pass_retries_only_the_gap_before_export() {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        let (started, waiting) = mpsc::channel();
        let (resume, release) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let mut requests = Vec::new();
            while requests.len() < 7 && Instant::now() < deadline {
                let Ok((mut stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut input = BufReader::new(&stream);
                let mut line = String::new();
                input.read_line(&mut line).unwrap();
                let path = line.split_whitespace().nth(1).unwrap().to_owned();
                for header in input.lines() {
                    if header.unwrap().is_empty() {
                        break;
                    }
                }
                if requests.len() == 1 {
                    started.send(()).unwrap();
                    release.recv_timeout(Duration::from_secs(5)).unwrap();
                }
                let status =
                    if path == "/2" && requests.iter().skip(2).filter(|p| *p == "/2").count() < 3 {
                        "503 Unavailable"
                    } else {
                        "200 OK"
                    };
                let body = format!("<p>正文{path}</p>");
                write!(stream,"HTTP/1.1 {status}\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
                requests.push(path);
            }
            requests
        });
        let mut workspace = test_workspace();
        let id = library::id(b"retry-after-last");
        let record = Record {
            id: id.clone(),
            book: Book {
                source: base.clone(),
                ..Default::default()
            },
            chapters: (1..=3)
                .map(|i| engine::Chapter {
                    title: format!("第{i}章"),
                    url: format!("{base}/{i}"),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        let paths: Vec<_> = (0..3)
            .map(|i| library::chapter_path(&workspace.root, &record, i).unwrap())
            .collect();
        workspace.library.records.push(record);
        let dest = workspace.root.join("complete.txt");
        let source = serde_json::json!({"bookSourceUrl":base,"ruleContent":{"content":"p@text"}});
        workspace.library.settings.download_threads = 1;
        library::save(&workspace.root, &workspace.library).unwrap();
        workspace.download(
            &id,
            None,
            std::slice::from_ref(&source),
            &egui::Context::default(),
        );
        waiting.recv_timeout(Duration::from_secs(6)).unwrap();
        workspace
            .transfer
            .job
            .as_ref()
            .unwrap()
            .cancel
            .store(true, Ordering::Relaxed);
        resume.send(()).unwrap();
        while workspace.transfer.job.is_some() {
            workspace.transfer.poll();
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(paths[0].is_file() && !paths[1].exists());
        let root = workspace.root.clone();
        drop(workspace);
        let mut workspace = Workspace::default();
        workspace.root = root;
        workspace.library = library::load(&workspace.root).unwrap();
        workspace.library.settings.download_threads = 4;
        workspace.download(
            &id,
            Some(dest.clone()),
            &[source],
            &egui::Context::default(),
        );
        while workspace.transfer.job.is_some() {
            workspace.transfer.poll();
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!workspace.transfer.error, "{}", workspace.transfer.status);
        let requests = server.join().unwrap();
        assert_eq!(&requests[..2], ["/1", "/2"]);
        let requests = &requests[2..];
        assert_eq!(requests.last().unwrap(), "/2");
        // The other chapter should finish while the failed chapter backs off.
        assert!(requests[..2].iter().any(|s| s == "/3"));
        assert_eq!(requests.iter().filter(|s| *s == "/2").count(), 4);
        assert_eq!(requests.iter().filter(|s| *s == "/3").count(), 1);
        let text = std::fs::read_to_string(&dest).unwrap();
        assert!(
            text.matches("正文/1").count() == 1
                && text.find("正文/2").unwrap() < text.find("正文/3").unwrap()
        );
        std::fs::remove_file(dest).unwrap();
        for path in &paths {
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(paths[0].parent().unwrap()).unwrap();
        cleanup(&workspace);
    }
    #[test]
    fn task_center_tracks_hidden_reading_jobs() {
        let ctx = egui::Context::default();
        for kind in ["原站下载", "缓存全书", "导出 TXT"] {
            let (resume, wait) = mpsc::channel();
            let job = background_transfer(
                &ctx,
                PathBuf::new(),
                kind,
                "test".into(),
                PathBuf::from("test"),
                move |sender, _| {
                    sender.send(Event::Transfer(1, 2, 0, false)).unwrap();
                    wait.recv_timeout(Duration::from_secs(3)).unwrap();
                    Ok("done".into())
                },
            );
            assert!(crate::background_tasks::active(&ctx));
            resume.send(()).unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while crate::background_tasks::active(&ctx) {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(matches!(
                job.receiver.try_recv(),
                Ok(Event::Transfer(1, 2, 0, false))
            ));
        }
    }
    #[test]
    fn original_download_cancel_is_independent() {
        fn pending<T>() -> (mpsc::Sender<Event<T>>, Job<T>) {
            let (tx, receiver) = mpsc::channel();
            (
                tx,
                Job {
                    receiver,
                    cancel: Arc::new(AtomicBool::new(false)),
                    online: true,
                    progress: None,
                },
            )
        }
        let mut workspace = Workspace::default();
        let (_fg, foreground) = pending();
        let (_bg, cache) = pending();
        let (tx, download) = pending();
        workspace.job = Some(foreground);
        workspace.transfer.job = Some(cache);
        workspace.original_download.job = Some(download);
        tx.send(Event::Transfer(35, 100, 0, true)).unwrap();
        workspace.original_download.poll();
        let job = workspace.original_download.job.as_ref().unwrap();
        assert_eq!(job.progress, Some((35, 100, 0, true)));
        job.cancel.store(true, Ordering::Relaxed);
        tx.send(Event::Done(Err("cancelled".into()))).unwrap();
        workspace.original_download.poll();
        assert!(workspace.original_download.job.is_none());
        assert_eq!(workspace.original_download.status, tr("任务已取消"));
        assert!(
            !workspace
                .job
                .as_ref()
                .unwrap()
                .cancel
                .load(Ordering::Relaxed)
        );
        assert!(
            !workspace
                .transfer
                .job
                .as_ref()
                .unwrap()
                .cancel
                .load(Ordering::Relaxed)
        );
    }
    #[test]
    fn offline_export_preserves_foreground_job_and_uses_cached_body() {
        let mut workspace = test_workspace();
        let ctx = egui::Context::default();
        let record = Record {
            id: library::id(b"cached"),
            chapters: vec![engine::Chapter {
                title: "第一章".into(),
                url: "one".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let path = library::chapter_path(&workspace.root, &record, 0).unwrap();
        library::write(&path, "已有正文".as_bytes()).unwrap();
        let destination = workspace.root.join("book.txt");
        let id = record.id.clone();
        workspace.library.records.push(record);
        workspace.download(&id, Some(destination.clone()), &[], &ctx);
        assert!(workspace.job.is_none());
        workspace.start(&ctx, |_, _| Err("foreground".into()));
        let deadline = Instant::now() + Duration::from_secs(5);
        while workspace.transfer.job.is_some() {
            workspace.transfer.poll();
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!workspace.transfer.error, "{}", workspace.transfer.status);
        assert!(
            !workspace
                .job
                .as_ref()
                .unwrap()
                .cancel
                .load(Ordering::Relaxed)
        );
        assert!(
            std::fs::read_to_string(&destination)
                .unwrap()
                .contains("第一章\n\n已有正文")
        );
        std::fs::remove_file(destination).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(path.parent().unwrap()).unwrap();
        cleanup(&workspace);
    }
    #[test]
    fn discover_restores_saved_source_after_reader_and_delayed_enable() {
        let ctx = egui::Context::default();
        let mut saved = test_workspace();
        let project = saved.root.with_extension("uybk");
        saved.root = library::root(&project);
        // Discovery now fetches HTML even when the source omits listing rules.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let selected = format!("http://{}/selected", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let server_stop = Arc::new(AtomicBool::new(false));
        let stop = server_stop.clone();
        let server = std::thread::spawn(move || {
            use std::io::{BufRead, BufReader, Write};
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut requested_rank = false;
            while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
                let Ok((mut stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut lines = BufReader::new(&stream).lines();
                let Some(Ok(request)) = lines.next() else {
                    continue;
                };
                for header in lines {
                    if header.unwrap_or_default().is_empty() {
                        break;
                    }
                }
                let body = if request.starts_with("GET /rank ") {
                    r#"{"books":[{"title":"Test Book","url":"/book/1"}]}"#
                } else { "<html></html>" };
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\n\r\n{body}");
                if request.starts_with("GET /rank ") {
                    requested_rank = true;
                }
            }
            assert!(requested_rank, "saved category was not requested");
        });
        let source = serde_json::json!({
            "bookSourceName": "Test",
            "bookSourceUrl": selected,
            "exploreUrl": "Latest::/new\nRanks::/rank",
            "ruleExplore": {"bookList":"$.books[*]", "name":"$.title", "bookUrl":"$.url"}
        });
        saved.enable_sources(true);
        saved.open_source(&source, &ctx);
        assert_eq!(
            library::load(&saved.root).unwrap().settings.last_source,
            selected
        );
        saved.library.settings.last_category = "/rank".into();
        library::save(&saved.root, &saved.library).unwrap();
        drop(saved);

        let mut workspace = Workspace::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            workspace.show_reader_body(ui, &project, "missing", &[]);
            workspace.show(ui, &project, &[]);
        });
        output.textures_delta.clear();
        assert!(workspace.job.is_none());
        workspace.enable_sources(true);
        let mut disabled = source.clone();
        disabled["enabled"] = Value::Bool(false);
        let mut output = ctx.run_ui(Default::default(), |ui| {
            workspace.show(ui, &project, std::slice::from_ref(&disabled));
        });
        output.textures_delta.clear();
        assert!(workspace.source.is_empty() && workspace.job.is_none());

        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                workspace.show(ui, &project, std::slice::from_ref(&source));
            });
            output.textures_delta.clear();
            if workspace.job.is_none() {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "source restoration did not finish"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        server_stop.store(true, Ordering::Relaxed);
        server.join().unwrap();
        assert_eq!(workspace.source, selected);
        assert_eq!(workspace.category, 2);
        assert!(workspace.error.is_empty(), "{}", workspace.error);
        assert_eq!(
            workspace.progress_version, 0,
            "restore must not rewrite the library"
        );
        cleanup(&workspace);
    }
    #[test]
    fn independent_reader_restores_its_existing_state() {
        let mut workspace = test_workspace();
        workspace.initialized = true;
        let id = library::id(b"reader state");
        workspace.library.records.push(Record {
            id: id.clone(),
            book: Book {
                title: "Book".into(),
                ..Default::default()
            },
            chapters: vec![engine::Chapter {
                title: "First".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        workspace.readers.insert(
            id.clone(),
            Reader {
                sample: false,
                layout: None,
                id: id.clone(),
                chapter: 0,
                paragraphs: paragraphs::parse("cached reader text"),
                narration: Narrator::default(),
                character_count: 16,
                scroll_offset: 0.0,
                heights: Default::default(),
                bottom_armed: false,
                restore: None,
            },
        );
        let ctx = egui::Context::default();
        let project = workspace.project.clone();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            workspace.show_reader_body(ui, &project, &id, &[])
        });
        output.textures_delta.clear();
        assert_eq!(workspace.reader.as_ref().unwrap().id, id);
        assert_eq!(
            workspace.reader.as_ref().unwrap().paragraphs[0].text,
            "cached reader text"
        );
        assert!(workspace.job.is_none());
        cleanup(&workspace);
    }
    #[test]
    fn cached_preview_preserves_library_progress_and_favorites() {
        let workspace = test_workspace();
        let root = &workspace.root;
        let record = Record {
            id: library::id(b"preview state"),
            book: Book {
                title: "Book".into(),
                source: "https://example.org".into(),
                url: "https://example.org/book".into(),
                ..Default::default()
            },
            chapters: vec![engine::Chapter {
                title: "First".into(),
                url: "https://example.org/chapter".into(),
                ..Default::default()
            }],
            favorite: false,
            history_hidden: true,
            position: library::Position {
                chapter: 0,
                paragraph: 7,
                updated_at: 42,
            },
            ..Default::default()
        };
        library::save(
            root,
            &Library {
                records: vec![record.clone()],
                ..Default::default()
            },
        )
        .unwrap();
        let path = library::chapter_path(root, &record, 0).unwrap();
        library::write(&path, b"first chapter preview").unwrap();
        let before = std::fs::read(root.join("library.json")).unwrap();
        let preview = load_preview(
            root,
            &record.book,
            Some(record.clone()),
            None,
            &AtomicBool::new(false),
            false,
        )
        .unwrap();
        assert_eq!(preview.paragraphs[0].text, "first chapter preview");
        assert!(load_preview(root, &record.book, Some(record.clone()), None, &AtomicBool::new(false), true).is_err());
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(path.parent().unwrap()).unwrap();
        cleanup(&workspace);
    }
    #[test]
    fn auto_next_requires_a_bottom_transition_and_does_not_repeat() {
        let mut armed = false;
        assert!(!reached_bottom(&mut armed, true, true, true, true));
        assert!(!reached_bottom(&mut armed, true, true, false, true));
        assert!(!reached_bottom(&mut armed, false, true, false, true));
        assert!(reached_bottom(&mut armed, true, true, false, true));
        assert!(!reached_bottom(&mut armed, true, true, false, true));
        assert!(!reached_bottom(&mut armed, false, true, false, false));
        assert!(!reached_bottom(&mut armed, true, true, false, false));
        assert!(!reached_bottom(&mut armed, true, true, false, true));
        assert!(!reached_bottom(&mut armed, true, false, false, true));
    }
    #[test]
    fn portable_progress_restores_reimported_text() {
        let mut workspace = test_workspace();
        let id = library::id(b"same novel");
        workspace
            .portable(&serde_json::json!({id.clone():{"chapter":1,"paragraph":8,"updated_at":42}}));
        workspace.add(Record {
            id: id.clone(),
            chapters: vec![Default::default(), Default::default()],
            favorite: true,
            ..Default::default()
        });
        assert_eq!(workspace.library.records[0].position.chapter, 1);
        assert_eq!(workspace.library.records[0].position.paragraph, 8);
        let snapshot = workspace.progress_snapshot();
        assert_eq!(snapshot[&id]["paragraph"], 8);
        assert!(snapshot[&id].get("content").is_none());
        cleanup(&workspace);
    }
    #[test]
    fn adding_history_to_shelf_preserves_progress() {
        let mut workspace = test_workspace();
        let book = Book {
            source: "source".into(),
            url: "url".into(),
            ..Default::default()
        };
        let id = library::id(b"source\nurl");
        workspace.library.records.push(Record {
            id,
            book: book.clone(),
            chapters: vec![Default::default()],
            position: library::Position {
                chapter: 0,
                paragraph: 9,
                updated_at: 50,
            },
            favorite: false,
            ..Default::default()
        });
        workspace.prepare(book, &[], false, &egui::Context::default());
        assert!(workspace.library.records[0].favorite);
        assert_eq!(workspace.library.records[0].position.paragraph, 9);
        cleanup(&workspace);
    }

    fn book(url: &str) -> Book {
        Book {
            url: url.into(),
            source: "source".into(),
            ..Default::default()
        }
    }
    #[test]
    fn duplicate_page_stops_loading() {
        let mut books = vec![book("one")];
        assert!(!merge_page(&mut books, vec![book("one")], 2));
        assert_eq!(books.len(), 1);
    }
    #[test]
    fn next_page_appends_without_losing_previous() {
        let mut books = vec![book("one")];
        assert!(merge_page(&mut books, vec![book("one"), book("two")], 2));
        assert_eq!(books.len(), 2);
        assert_eq!(books[0].url, "one");
    }
    #[test]
    fn first_page_replaces_old_category() {
        let mut books = vec![book("old")];
        assert!(merge_page(&mut books, vec![book("new")], 1));
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].url, "new");
        assert!(!merge_page(&mut books, vec![], 2));
    }
}
