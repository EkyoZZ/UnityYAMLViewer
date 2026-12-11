//! Visible-only Prefab cards: one worker, up to fifteen adaptive-rate particle slots.
use super::*;
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};
static WORKER_BUSY: AtomicBool = AtomicBool::new(false);
const INTERVAL: Duration = Duration::from_millis(67);
const MAX_DYNAMIC: usize = 18;
const SCENE_BUDGET: usize = 512*1024*1024;
struct WorkerPermit;
impl Drop for WorkerPermit {
    fn drop(&mut self) {
        WORKER_BUSY.store(false, Ordering::Release);
    }
}
struct Prepared {
    root: PathBuf,
    catalog: Arc<HashMap<String, PathBuf>>,
    scene: crate::model_preview::FolderScene,
}
struct Job {
    path: PathBuf,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Result<Prepared, String>>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
struct Entry {
    scene: Option<crate::model_preview::FolderScene>,
    image: Option<egui::TextureHandle>,
    error: Option<String>,
    warnings: Vec<String>,
    dynamic: bool,
    resource_bytes: usize,
    capture: crate::render_system::SnapshotResult,
    pending: bool,
    last_capture: Option<Instant>,
    last_tick: Option<Instant>,
    last_seen: u64,
    playing_this_frame: bool,
}
impl Default for Entry {
    fn default() -> Self {
        Self {
            scene: None,
            image: None,
            error: None,
            warnings: Vec::new(),
            dynamic: false,
            resource_bytes: 0,
            capture: Arc::new(Mutex::new(None)),
            pending: false,
            last_capture: None,
            last_tick: None,
            last_seen: 0,
            playing_this_frame: false,
        }
    }
}
#[derive(Default)]
pub(super) struct Previews {
    entries: HashMap<PathBuf, Entry>,
    catalogs: HashMap<PathBuf, Arc<HashMap<String, PathBuf>>>,
    job: Option<Job>,
    frame: u64,
    playing: usize,
    rotation_paths: Vec<PathBuf>,
    rotation_started: Option<Instant>,
    allowed: std::collections::HashSet<PathBuf>,
    capture_latency_ms: Option<f64>,
}
pub(super) fn supported(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("prefab"))
}
impl Previews {
    pub fn plan_visible(&mut self, paths: Vec<PathBuf>, hover: Option<&Path>, ctx: &egui::Context) {
        let paths: Vec<_> = paths
            .into_iter()
            .filter(|path| {
                self.entries
                    .get(path)
                    .is_some_and(|entry| entry.dynamic && entry.error.is_none())
            })
            .collect();
        if self.rotation_paths != paths || self.rotation_started.is_none() {
            self.rotation_paths = paths;
            self.rotation_started = Some(Instant::now());
        }
        let turn = self
            .rotation_started
            .map_or(0, |start| start.elapsed().as_secs() as usize / 2);
        let costs:Vec<_>=self.rotation_paths.iter().map(|path|(path.clone(),self.entries[path].resource_bytes)).collect();
        self.allowed = budgeted_slots(&costs, hover, turn, MAX_DYNAMIC, SCENE_BUDGET);
        if self.rotation_paths.len() > MAX_DYNAMIC || self.allowed.len()<self.rotation_paths.len() {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }
    pub fn begin(&mut self, ctx: &egui::Context) {
        self.frame = ctx.cumulative_frame_nr();
        self.playing = 0;
        let result = match self.job.as_ref().map(|job| job.receiver.try_recv()) {
            Some(Ok(result)) => Some(result),
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                Some(Err("Prefab preparation stopped".into()))
            }
            _ => None,
        };
        if let Some(result) = result {
            let job = self.job.take().unwrap();
            let path = job.path.clone();
            if job.cancel.load(Ordering::Relaxed) {
                return;
            }
            match result {
                Ok(prepared) => {
                    if self.catalogs.len() >= 2 && !self.catalogs.contains_key(&prepared.root) {
                        self.catalogs.clear();
                    }
                    self.catalogs.insert(prepared.root, prepared.catalog);
                    if let Some(entry) = self.entries.get_mut(&path) {
                        entry.dynamic = prepared.scene.dynamic();
                        entry.resource_bytes = prepared.scene.resource_bytes();
                        entry.warnings = prepared.scene.warnings.clone();
                        entry.scene = Some(prepared.scene);
                        entry.error = None;
                    }
                }
                Err(error) => {
                    if let Some(entry) = self.entries.get_mut(&path) {
                        entry.error = Some(error);
                    }
                }
            }
        }
        let mut latency=0_f64;
        for (path, entry) in &mut self.entries {
            entry.playing_this_frame = false;
            let captured = entry.capture.lock().unwrap().take();
            if let Some(result) = captured {
                if let Some(last)=entry.last_capture {let elapsed=last.elapsed();if elapsed<Duration::from_secs(1){latency=latency.max(elapsed.as_secs_f64()*1000.);}}
                entry.pending = false;
                match result {
                    Ok(image) => {
                        if let Some(texture) = &mut entry.image {
                            texture.set(image, egui::TextureOptions::LINEAR);
                        } else {
                            entry.image = Some(ctx.load_texture(
                                format!("prefab-card:{}", path.display()),
                                image,
                                egui::TextureOptions::LINEAR,
                            ));
                        }
                        if !entry.dynamic {
                            entry.scene = None;
                        }
                    }
                    Err(error) => {
                        entry.error = Some(error);
                        entry.scene = None;
                    }
                }
            }
        }
        if latency>0.{self.capture_latency_ms=Some(self.capture_latency_ms.map_or(latency,|old|old*0.8+latency*0.2));}
        if self.job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
    pub fn show(
        &mut self,
        ui: &egui::Ui,
        path: &Path,
        root: &Path,
        rect: egui::Rect,
    ) -> Option<String> {
        if !ui.is_rect_visible(rect) || ui.ctx().input(|i| i.viewport().minimized == Some(true)) {
            return None;
        }
        let frame = self.frame;
        let interval=adaptive_interval(self.capture_latency_ms);
        let entry = self.entries.entry(path.to_owned()).or_default();
        let contiguous = entry.last_seen == frame.saturating_sub(1);
        entry.last_seen = frame;
        let animate = entry.dynamic
            && entry.error.is_none()
            && self.allowed.contains(path)
            && self.playing < MAX_DYNAMIC;
        entry.playing_this_frame = animate;
        if animate {
            self.playing += 1;
        }
        if !animate || !contiguous {
            entry.last_tick = None;
        }
        if let Some(image) = &entry.image {
            let side = rect.width().min(rect.height());
            ui.painter().image(
                image.id(),
                egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side)),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                egui::Color32::WHITE,
            );
        } else {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                tr(if entry.error.is_some() {
                    "预览不可用"
                } else {
                    "准备预览快照"
                }),
                egui::FontId::proportional(13.),
                ui.visuals().weak_text_color(),
            );
        }
        if entry.error.is_none() && !entry.pending && (entry.image.is_none() || animate) {
            let now = Instant::now();
            let due = entry
                .last_capture
                .is_none_or(|last| now.saturating_duration_since(last) >= interval);
            if due {
                if let Some(scene) = &mut entry.scene {
                    let dt = if animate {
                        entry.last_tick.replace(now).map_or(0., |last| {
                            let elapsed = now.saturating_duration_since(last);
                            if elapsed > Duration::from_secs(1) {
                                0.
                            } else {
                                elapsed.as_secs_f64().min(0.25)
                            }
                        })
                    } else {
                        0.
                    };
                    let (scene, groups, projection, time) = scene.frame(dt);
                    entry.pending = true;
                    entry.last_capture = Some(now);
                    ui.painter()
                        .add(crate::render_system::snapshot_projected_callback(
                            rect.intersect(ui.clip_rect()),
                            scene,
                            Some(groups),
                            projection,
                            time,
                            entry.capture.clone(),
                            ui.ctx().clone(),
                        ));
                }
            }
        }
        let needs_prepare = entry.error.is_none()
            && entry.scene.is_none()
            && (entry.image.is_none() || animate)
            && !entry.pending;
        let details = entry
            .error
            .clone()
            .or_else(|| (!entry.warnings.is_empty()).then(|| entry.warnings.join("\n")));
        if animate {
            ui.ctx().request_repaint_after(interval);
        }
        if needs_prepare && self.job.is_none() {
            if crate::render_system::available() {
                self.start(path, root, ui.ctx());
            } else {
                self.entries.get_mut(path).unwrap().error = Some(tr("GPU预览不可用").into());
            }
        }
        details
    }
    fn start(&mut self, path: &Path, fallback: &Path, ctx: &egui::Context) {
        if WORKER_BUSY
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            ctx.request_repaint_after(INTERVAL);
            return;
        }
        let permit = WorkerPermit;
        let root = project_root(path, fallback);
        let cached = self.catalogs.get(&root).cloned();
        let path = path.to_owned();
        let worker_path = path.clone();
        let ctx = ctx.clone();
        let (tx, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        self.job = Some(Job {
            path,
            cancel,
            receiver,
        });
        std::thread::spawn(move || {
            let _permit = permit;
            let result = (|| {
                let catalog = match cached {
                    Some(catalog) => catalog,
                    None => Arc::new(scan_catalog(&root, &stop)?),
                };
                if stop.load(Ordering::Relaxed) {
                    return Err("Preview cancelled".into());
                }
                let metadata = std::fs::metadata(&worker_path).map_err(|e| e.to_string())?;
                if metadata.len() > 16 * 1024 * 1024 {
                    return Err("Prefab thumbnail source exceeds 16 MiB".into());
                }
                let text = std::fs::read_to_string(&worker_path).map_err(|e| e.to_string())?;
                let documents = crate::parse_unity_yaml(&text);
                let documents = crate::static_preview::prefab::thumbnail_documents(
                    &documents, &catalog, &stop,
                )?;
                let scene =
                    crate::model_preview::FolderScene::prepare(&documents, &catalog, &stop)?;
                if stop.load(Ordering::Relaxed) {
                    return Err("Preview cancelled".into());
                }
                Ok(Prepared {
                    root,
                    catalog,
                    scene,
                })
            })();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub fn finish(&mut self) {
        if let Some(job) = &self.job {
            if self
                .entries
                .get(&job.path)
                .is_none_or(|entry| entry.last_seen != self.frame)
            {
                job.cancel.store(true, Ordering::Relaxed);
            }
        }
        for entry in self.entries.values_mut() {
            if entry.last_seen != self.frame {
                entry.last_tick = None;
            }
        }
        while self.entries.values().filter(|entry|entry.scene.is_some()).count()>MAX_DYNAMIC
            || self.entries.values().filter(|entry|entry.scene.is_some()).map(|entry|entry.resource_bytes).sum::<usize>()>SCENE_BUDGET
        {
            let evicted = self
                .entries
                .iter()
                .filter(|(_, entry)| entry.scene.is_some() && !entry.pending)
                .min_by_key(|(_, entry)| (entry.playing_this_frame, entry.last_seen))
                .map(|(path, _)| path.clone());
            let Some(path) = evicted else {
                break;
            };
            self.entries.get_mut(&path).unwrap().scene = None;
        }
        while self.entries.len() > 64 {
            let evicted = self
                .entries
                .iter()
                .filter(|(_, entry)| !entry.pending)
                .min_by_key(|(_, entry)| (entry.playing_this_frame, entry.last_seen))
                .map(|(path, _)| path.clone());
            let Some(path) = evicted else {
                break;
            };
            self.entries.remove(&path);
        }
    }
}
impl Previews {
    pub fn suspend(&mut self) {
        self.allowed.clear();
        self.capture_latency_ms=None;
        self.rotation_started = None;
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        for entry in self.entries.values_mut() {
            entry.last_tick = None;
        }
    }
}
fn adaptive_interval(latency_ms: Option<f64>) -> Duration {
    Duration::from_millis(latency_ms.map_or(67., |ms| (ms * 1.5).clamp(67., 200.)) as u64)
}
fn budgeted_slots(paths: &[(PathBuf, usize)], hover: Option<&Path>, turn: usize, limit: usize, budget: usize) -> std::collections::HashSet<PathBuf> {
    let mut slots=std::collections::HashSet::new();
    let mut used=0usize;
    let mut add=|path:&PathBuf,cost:usize| {
        if slots.len()<limit && !slots.contains(path) && cost<=budget.saturating_sub(used) {
            used+=cost;
            slots.insert(path.clone());
        }
    };
    if let Some((path,cost))=paths.iter().find(|(path,_)|Some(path.as_path())==hover) {add(path,*cost);}
    for offset in 0..paths.len() {
        let (path,cost)=&paths[(turn+offset)%paths.len()];
        add(path,*cost);
    }
    slots
}
pub(super) fn playback_slots(
    paths: &[PathBuf],
    hover: Option<&Path>,
    turn: usize,
    limit: usize,
) -> std::collections::HashSet<PathBuf> {
    let mut slots = std::collections::HashSet::new();
    if limit == 0 || paths.is_empty() {
        return slots;
    }
    if let Some(path) =
        hover.filter(|path| paths.iter().any(|candidate| candidate.as_path() == *path))
    {
        slots.insert(path.to_owned());
    }
    for offset in 0..paths.len() {
        if slots.len() >= limit {
            break;
        }
        slots.insert(paths[(turn + offset) % paths.len()].clone());
    }
    slots
}
fn project_root(path: &Path, fallback: &Path) -> PathBuf {
    for parent in path.ancestors().skip(1) {
        if parent.join("Assets").is_dir() {
            return parent.to_owned();
        }
    }
    fallback.to_owned()
}
fn scan_catalog(root: &Path, stop: &AtomicBool) -> Result<HashMap<String, PathBuf>, String> {
    let mut stack = if root.join("Assets").is_dir() {
        vec![
            root.join("Assets"),
            root.join("Packages"),
            root.join("Library/PackageCache"),
        ]
    } else {
        vec![root.to_owned()]
    };
    let mut catalog = HashMap::new();
    while let Some(directory) = stack.pop() {
        if stop.load(Ordering::Relaxed) {
            return Err("Preview cancelled".into());
        }
        let Ok(children) = read_directory(&directory) else {
            continue;
        };
        for child in children {
            if stop.load(Ordering::Relaxed) {
                return Err("Preview cancelled".into());
            }
            if child.directory {
                stack.push(child.path);
                continue;
            }
            if !child
                .path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("meta"))
            {
                continue;
            }
            if std::fs::metadata(&child.path).map_or(true, |m| m.len() > 64 * 1024) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&child.path) {
                if let Some(guid) = text
                    .lines()
                    .find_map(|line| line.strip_prefix("guid: "))
                    .map(str::trim)
                    .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                {
                    catalog.insert(guid.to_ascii_lowercase(), child.path.with_extension(""));
                }
            }
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eighteen_visible_scenes_fit_and_budget_preserves_hover_priority() {
        let paths:Vec<_>=(0..18).map(|n|(PathBuf::from(format!("effect{n}")),1024)).collect();
        assert_eq!(budgeted_slots(&paths,None,0,MAX_DYNAMIC,SCENE_BUDGET).len(),18);
        let heavy:Vec<_>=paths.iter().map(|(p,_)|(p.clone(),64*1024*1024)).collect();
        let selected=budgeted_slots(&heavy,Some(&heavy[14].0),0,MAX_DYNAMIC,SCENE_BUDGET);
        assert_eq!(selected.len(),8);
        assert!(selected.contains(&heavy[14].0));
        assert!(budgeted_slots(&[],None,0,15,0).is_empty());
    }
    #[test]
    fn capture_latency_reduces_frame_rate_with_bounded_intervals() {
        assert_eq!(adaptive_interval(None),INTERVAL);
        assert_eq!(adaptive_interval(Some(80.)),Duration::from_millis(120));
        assert_eq!(adaptive_interval(Some(500.)),Duration::from_millis(200));
    }
    #[test]
    fn playback_rotation_reaches_every_visible_card_and_hover_has_priority() {
        let paths: Vec<PathBuf> = ["row0-col0", "row0-col1", "row0-col2", "row1-col0"]
            .into_iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(
            playback_slots(&paths, None, 0, 2),
            [paths[0].clone(), paths[1].clone()].into_iter().collect()
        );
        let mut visited = std::collections::HashSet::new();
        for turn in 0..paths.len() {
            let slots = playback_slots(&paths, Some(&paths[3]), turn, 2);
            assert!(slots.contains(&paths[3]));
            assert_eq!(slots.len(), 2);
            visited.extend(slots);
        }
        assert_eq!(visited.len(), paths.len());
        assert!(playback_slots(&[], None, 0, 2).is_empty());
    }
    #[test]
    fn invisible_prefab_cards_do_not_prepare_or_allocate_entries() {
        let ctx = egui::Context::default();
        let mut previews = Previews::default();
        let _ = crate::egui_compat::run_headless(
            &ctx,
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800., 600.),
                )),
                ..Default::default()
            },
            |ctx| {
                crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                    previews.begin(ctx);
                    previews.show(
                        ui,
                        Path::new("not-opened.prefab"),
                        Path::new("."),
                        egui::Rect::from_min_size(egui::pos2(0., 2000.), egui::Vec2::splat(192.)),
                    );
                    previews.finish();
                });
            },
        );
        assert!(previews.entries.is_empty());
        assert!(previews.job.is_none());
    }
    #[test]
    fn switching_to_tree_clears_particle_clocks_without_advancing_time() {
        let mut previews = Previews::default();
        previews.entries.insert(
            "effect.prefab".into(),
            Entry {
                dynamic: true,
                last_tick: Some(Instant::now() - Duration::from_secs(60)),
                ..Default::default()
            },
        );
        previews.suspend();
        assert!(
            previews.entries[Path::new("effect.prefab")]
                .last_tick
                .is_none()
        );
    }
}
