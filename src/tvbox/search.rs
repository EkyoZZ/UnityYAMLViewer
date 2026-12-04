use super::*;

#[derive(Default)]
pub(super) struct Suggestions {
    site: String,
    declared: Vec<(String, Vec<String>)>,
    groups: Vec<(String, Vec<String>)>,
    requested: bool,
    pending: Option<mpsc::Receiver<Vec<(String, Vec<String>)>>>,
}
fn words(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|item| {
                    item.as_str()
                        .or_else(|| item["keyword"].as_str())
                        .or_else(|| item["name"].as_str())
                        .or_else(|| item["vod_name"].as_str())
                })
                .map(str::trim)
                .filter(|word| !word.is_empty())
                .take(16)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
impl Suggestions {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn update(&mut self, site: &str, value: &Value) {
        if self.site != site {
            self.reset();
            self.site = site.into();
        }
        for field in ["hot_search", "hotSearch", "search_hot", "hot"] {
            if let Some(value) = value.get(field) {
                let list = words(value);
                if !list.is_empty() {
                    self.declared = vec![(tr("热门搜索").into(), list)];
                    break;
                }
            }
        }
    }
    pub fn ensure(
        &mut self,
        ctx: &egui::Context,
        site: Site,
        classes: &[(String, String)],
        lease: Option<ServiceLease>,
    ) {
        if self.requested {
            return;
        }
        self.requested = true;
        let categories: Vec<_> = classes
            .iter()
            .filter(|(_, name)| name.contains('热') || name.contains('榜') || name.contains("排行"))
            .take(4)
            .cloned()
            .collect();
        if categories.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _lease = lease;
            let groups = std::thread::scope(|scope| {
                let tasks: Vec<_> = categories
                    .into_iter()
                    .map(|(id, name)| {
                        let site = site.clone();
                        scope.spawn(move || {
                            let state = BrowseState {
                                site: site.key.clone(),
                                category: id,
                                page: 1,
                                query: String::new(),
                                search: false,
                            };
                            let value = fetch_content(&site, &state, false, false).ok()?;
                            let movies = movies(&value).ok()?;
                            let mut seen = HashSet::new();
                            let names: Vec<_> = movies
                                .into_iter()
                                .map(|movie| movie.vod_name)
                                .filter(|name| !name.trim().is_empty() && seen.insert(name.clone()))
                                .take(10)
                                .collect();
                            (!names.is_empty()).then_some((name, names))
                        })
                    })
                    .collect();
                tasks
                    .into_iter()
                    .filter_map(|task| task.join().ok().flatten())
                    .collect()
            });
            let _ = tx.send(groups);
            ctx.request_repaint();
        });
    }
    pub fn show(&mut self, ui: &mut egui::Ui, history: &[String]) -> (Option<String>, bool) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(groups) => {
                    self.groups = groups;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(_) => {}
            }
        }
        let mut chosen = None;
        let mut clear_history = false;
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.spacing_mut().button_padding.y = 1.0;
        egui::ScrollArea::vertical()
            .id_salt("tvbox_search_suggestions")
            .max_height((ui.ctx().screen_rect().height() * 0.55).min(460.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(tr("搜索历史"));
                    clear_history = ui.add_enabled(!history.is_empty(), egui::Button::new(tr("清空历史")).small()).clicked();
                });
                if history.is_empty() {
                    ui.weak(tr("暂无搜索记录"));
                } else {
                    ui.horizontal_wrapped(|ui| {
                        for word in history {
                            if ui.button(word).clicked() {
                                chosen = Some(word.clone());
                            }
                        }
                    });
                }
                for (name, words) in self.declared.iter().chain(self.groups.iter()) {
                    ui.add_space(4.0);
                    ui.strong(name);
                    ui.horizontal_wrapped(|ui| {
                        for word in words {
                            if ui.button(word).clicked() {
                                chosen = Some(word.clone());
                            }
                        }
                    });
                }
            });
        (chosen, clear_history)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_hot_words_ignore_empty_entries() {
        assert_eq!(
            words(&json!(["Movie A",{"keyword":"Movie B"},{"name":""},null])),
            vec!["Movie A", "Movie B"]
        );
    }
}
