use super::*;
use crate::localization::tr;

type Request = (PathBuf, usize, u64);
struct Data {
    names: Vec<String>,
    timeline: Option<ReadOnlyTimeline>,
    file_has_timeline: bool,
}

#[derive(Default)]
pub(super) struct Preview {
    source_revision: u64,
    desired: Option<Request>,
    pending: Option<(Request, mpsc::Receiver<Result<Data, String>>)>,
    data: Option<(Request, Data)>,
    error: Option<String>,
    time: f64,
}

impl Preview {
    pub fn select(&mut self, path: Option<&Path>) {
        if self.desired.as_ref().map(|r| r.0.as_path()) == path {
            return;
        }
        self.desired = path.map(|path| (path.to_path_buf(), 0, 0));
        self.data = None;
        self.error = None;
        self.time = 0.0;
    }
    pub fn invalidate(&mut self, path: &Path) {
        if let Some(request) = &mut self.desired
            && request.0 == path
        {
            request.2 = request.2.wrapping_add(1);
            self.error = None;
        }
    }
    pub fn poll(&mut self, ctx: &egui::Context) {
        let (generation, changes) =
            crate::animation_workspace::revisions::changed_since(ctx, self.source_revision);
        self.source_revision = generation;
        for (path, _) in changes {
            self.invalidate(&path);
        }
        if let Some((request, rx)) = &self.pending {
            let result = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Timeline worker disconnected".into()))
                }
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                if self.desired.as_ref() == Some(request) {
                    match result {
                        Ok(data) => {
                            self.data = Some((request.clone(), data));
                            self.error = None;
                        }
                        Err(e) => {
                            self.data = None;
                            self.error = Some(e);
                        }
                    }
                }
                self.pending = None;
            }
        }
        if self.pending.is_none()
            && self.error.is_none()
            && self
                .desired
                .as_ref()
                .is_some_and(|r| self.data.as_ref().map(|d| &d.0) != Some(r))
        {
            let request = self.desired.clone().unwrap();
            let worker = request.clone();
            let ctx = ctx.clone();
            let (tx, rx) = mpsc::channel();
            self.pending = Some((request, rx));
            std::thread::spawn(move || {
                let result = std::panic::catch_unwind(|| load(&worker.0, worker.1))
                    .unwrap_or_else(|_| Err("Timeline worker panicked".into()));
                let _ = tx.send(result);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
                ctx.request_repaint_of(egui::ViewportId(window_id()));
            });
        }
        if self.pending.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    pub fn availability(&self) -> Option<(&Path, bool)> {
        let (request, data) = self.data.as_ref()?;
        (self.desired.as_ref() == Some(request))
            .then_some((request.0.as_path(), data.file_has_timeline))
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let Some(request) = self.desired.clone() else {
            return;
        };
        let mut selected = request.1;
        ui.horizontal(|ui| {
            ui.strong(tr("时间轴（只读）"));
            let data = self
                .data
                .as_ref()
                .filter(|(loaded, _)| loaded.0 == request.0)
                .map(|(_, data)| data);
            let picker = data.filter(|data| data.timeline.is_some() || data.names.len() > 1);
            let reserved = if picker.is_some() {
                (ui.available_width() * 0.4).clamp(100.0, 180.0) + ui.spacing().item_spacing.x
            } else {
                0.0
            };
            let width = (ui.available_width() - reserved).max(24.0);
            ui.add_sized(
                [width, ui.spacing().interact_size.y],
                egui::Label::new(request.0.file_name().unwrap_or_default().to_string_lossy())
                    .truncate(),
            )
            .on_hover_text(request.0.display().to_string());
            if let Some(data) = picker {
                clip_picker(ui, &data.names, &mut selected);
            }
        });
        if selected != request.1 {
            self.desired = Some((request.0.clone(), selected, request.2));
            self.time = 0.0;
            self.error = None;
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            return;
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
            return;
        }
        if let Some((loaded, data)) = &mut self.data
            && *loaded == request
        {
            if let Some(timeline) = &mut data.timeline {
                ui.push_id((&request.0, request.1), |ui| {
                    editing::publish(ui.ctx(), None, 0..0);
                    timeline.show_grid(ui, &mut self.time);
                });
            } else {
                ui.weak(tr("没有可预览的时间轴"));
            }
            return;
        }
        ui.spinner();
        ui.label(tr("正在加载时间轴…"));
    }
}
fn clip_picker(ui: &mut egui::Ui, names: &[String], selected: &mut usize) {
    egui::ComboBox::from_id_salt("batch_timeline_clip")
        .width(ui.available_width().clamp(80.0, 180.0))
        .selected_text(names.get(*selected).map(String::as_str).unwrap_or("—"))
        .show_ui(ui, |ui| {
            for (index, name) in names.iter().enumerate() {
                ui.selectable_value(selected, index, name);
            }
        });
}
fn load(path: &Path, selected: usize) -> Result<Data, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("Timeline input exceeds 64 MiB".into());
    }
    let source = fs::read(path).map_err(|e| e.to_string())?;
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("anim"))
    {
        let text = std::str::from_utf8(&source).map_err(|e| e.to_string())?;
        let docs = parse_unity_yaml(text);
        let clips: Vec<_> = docs
            .iter()
            .filter(|d| d.type_name == "AnimationClip")
            .collect();
        let clip = clips.get(selected);
        let file_has_timeline = clips.iter().any(|clip| {
            let tree = animation_path_tree(&clip.text);
            let mut bindings = Vec::new();
            collect_animation_bindings(&tree, &mut bindings);
            let duration = animation_stop_time(&clip.text, &bindings);
            bindings
                .iter()
                .flat_map(|binding| &binding.keyframes)
                .any(|key| (0.0..=duration).contains(&key.time))
        });
        let names = clips
            .iter()
            .map(|d| {
                let name = d
                    .text
                    .lines()
                    .find_map(|l| l.strip_prefix("  m_Name:"))
                    .unwrap_or("")
                    .trim();
                format!("{name} ({})", d.file_id)
            })
            .collect();
        Ok(Data {
            names,
            timeline: clip
                .map(|clip| ReadOnlyTimeline::new(clip.text.to_string()))
                .filter(ReadOnlyTimeline::has_keyframes),
            file_has_timeline,
        })
    } else {
        let scene = load_fbx(&source)?;
        let meta = read_optional_fbx_meta(&path.with_added_extension("meta"))?;
        let meta =
            std::str::from_utf8(meta.as_deref().unwrap_or_default()).map_err(|e| e.to_string())?;
        let scale = crate::model_preview::importer_scale(meta, scene.settings.unit_meters)?;
        let mut clips: Vec<(String, &ufbx::AnimStack, (f64, f64))> = scene
            .anim_stacks
            .iter()
            .map(|stack| {
                (
                    format!("Take: {}", stack.element.name),
                    &**stack,
                    (stack.time_begin, stack.time_end),
                )
            })
            .collect();
        for fields in split_clip_fields(meta) {
            let take = clip_field(&fields, "takeName")
                .ok_or("Split Clip missing takeName")?
                .trim_matches(['\'', '"']);
            let first: f64 = clip_field(&fields, "firstFrame")
                .ok_or("Missing firstFrame")?
                .parse()
                .map_err(|_| "Invalid firstFrame")?;
            let last: f64 = clip_field(&fields, "lastFrame")
                .ok_or("Missing lastFrame")?
                .parse()
                .map_err(|_| "Invalid lastFrame")?;
            let stack = find_fbx_stack(&scene, take)?;
            clips.push((
                format!("Clip: {}", clip_field(&fields, "name").unwrap_or(take)),
                stack,
                fbx_time_range(stack, Some((first, last)), scene.settings.frames_per_second),
            ));
        }
        let file_has_timeline = clips.iter().any(|(_, stack, range)| {
            stack.layers.iter().any(|layer| {
                layer.anim_props.iter().any(|prop| {
                    prop.element.type_ == ufbx::ElementType::Node
                        && scene
                            .nodes
                            .get(prop.element.typed_id as usize)
                            .is_some_and(|node| !node.is_root)
                        && matches!(
                            prop.prop_name.as_ref(),
                            "Lcl Translation" | "Lcl Rotation" | "Lcl Scaling"
                        )
                        && prop.anim_value.curves.iter().flatten().any(|curve| {
                            curve.keyframes.iter().any(|key| {
                                key.time.is_finite()
                                    && key.value.is_finite()
                                    && key.time >= range.0 - 1e-8
                                    && key.time <= range.1 + 1e-8
                            })
                        })
                })
            })
        });
        let Some((_, stack, range)) = clips.get(selected) else {
            return Ok(Data {
                names: Vec::new(),
                timeline: None,
                file_has_timeline,
            });
        };
        if !range.0.is_finite() || !range.1.is_finite() || range.1 < range.0 {
            return Err("Invalid timeline range".into());
        }
        let yaml = fbx_key_timeline(&scene, stack, "7400000", *range, scale);
        Ok(Data {
            names: clips.iter().map(|c| c.0.clone()).collect(),
            timeline: Some(ReadOnlyTimeline::new(yaml)).filter(ReadOnlyTimeline::has_keyframes),
            file_has_timeline,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_clip_keeps_other_choices_and_only_wholly_empty_files_are_gray() {
        let temp = super::super::tests::Temp::new();
        let path = temp.0.join("mixed.anim");
        let empty = "--- !u!74 &74\nAnimationClip:\n  m_Name: Empty\n  m_StopTime: 0\n";
        fs::write(&path, format!("{}{}", empty, super::super::tests::clip(75))).unwrap();
        let first = load(&path, 0).unwrap();
        assert_eq!(first.names.len(), 2);
        assert!(first.timeline.is_none());
        assert!(first.file_has_timeline);
        let second = load(&path, 1).unwrap();
        assert!(second.timeline.is_some());
        assert!(second.file_has_timeline);
        fs::write(&path, empty).unwrap();
        let data = load(&path, 0).unwrap();
        assert!(!data.file_has_timeline);
        assert!(data.timeline.is_none());
        fs::write(&path, "--- !u!1 &1\nGameObject:\n  m_Name: No clip\n").unwrap();
        let data = load(&path, 0).unwrap();
        assert!(data.names.is_empty());
        assert!(!data.file_has_timeline);
        let bad = temp.0.join("bad.fbx");
        fs::write(&bad, "invalid fbx").unwrap();
        assert!(
            load(&bad, 0).is_err(),
            "Corrupt input must remain an error, not an empty animation"
        );
    }
    #[test]
    fn selection_loads_readonly_multi_clip_data_without_modifying_source() {
        let temp = super::super::tests::Temp::new();
        let path = temp.0.join("two.anim");
        let source = format!(
            "{}{}",
            super::super::tests::clip(74),
            super::super::tests::clip(75)
        );
        fs::write(&path, &source).unwrap();
        let data = load(&path, 1).unwrap();
        assert_eq!(data.names.len(), 2);
        assert!(data.names[1].contains("75"));
        assert_eq!(fs::read_to_string(path).unwrap(), source);
    }
}
