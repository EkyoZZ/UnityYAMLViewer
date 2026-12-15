//! Native subscription and station settings; edits persist without an Apply step.
use super::*;
impl Project {
    fn import_subscription(&mut self, ui: &mut egui::Ui, busy: bool, kind: &str, changed: &mut bool, reload: &mut bool) {
        if !ui.add_enabled(!busy && self.doc.subscriptions.len() < 16, egui::Button::new(tr("导入订阅"))).clicked() {
            return;
        }
        let ext = if kind == "cms" { "json" } else { "zip" };
        let Some(path) = rfd::FileDialog::new().add_filter(ext, &[ext]).pick_file() else { return };
        if !path.extension().is_some_and(|s| s.eq_ignore_ascii_case(ext)) {
            self.error = tr("订阅文件无效或不完整").into();
            return;
        }
        let mut source = subscriptions::Subscription::blank();
        source.kind = kind.into();
        match subscription_io::import(&path, &mut source) {
            Ok(true) => {
                self.doc.subscriptions.push(source);
                *changed = true;
                *reload = true;
            }
            Ok(false) => {}
            Err(error) => self.error = error,
        }
    }

    fn subscription_rows(
        &mut self,
        ui: &mut egui::Ui,
        busy: bool,
        kind: &str,
        changed: &mut bool,
        reload: &mut bool,
        refresh: &mut Option<Option<String>>,
        remove: &mut Option<String>,
    ) {
        for source in self
            .doc
            .subscriptions
            .iter_mut()
            .filter(|source| source.kind == kind)
        {
            ui.push_id(source.id.clone(), |ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.checkbox(&mut source.enabled, tr("启用")).changed() {
                                *changed = true;
                                *reload = true;
                            }
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut source.name)
                                        .hint_text(tr("订阅名称"))
                                        .desired_width(100.0),
                                )
                                .changed()
                            {
                                *changed = true;
                                if kind == "cms" {
                                    let key = source.key("cms");
                                    for site in self
                                        .all_sites
                                        .iter_mut()
                                        .chain(self.sites.iter_mut())
                                        .filter(|site| site.key == key)
                                    {
                                        site.name = if source.name.trim().is_empty() {
                                            "CMS".into()
                                        } else {
                                            source.name.clone()
                                        };
                                    }
                                }
                            }
                            let button_width = |label: &str| {
                                ui.painter().layout_no_wrap(tr(label).to_owned(), egui::TextStyle::Button.resolve(ui.style()), ui.visuals().text_color()).size().x
                                    + ui.spacing().button_padding.x * 2.0 + ui.spacing().item_spacing.x
                            };
                            let has_center = self.services.contains_key(&subscriptions::service_key(source));
                            let reserved = button_width("选择文件…") + button_width("刷新订阅") + button_width("导出订阅") + button_width("删除")
                                + if has_center { button_width("源配置中心") } else { 0.0 };
                            let width = (ui.available_width() - reserved - 8.0).max(100.0);
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut source.source)
                                        .hint_text(tr(if kind == "cms" {
                                            "CMS 接口或多站点 JSON 地址"
                                        } else {
                                            "网址或本地 JS 路径"
                                        }))
                                        .desired_width(width),
                                )
                                .changed()
                            {
                                *changed = true;
                                *reload = true;
                            }
                            if ui.button(tr("选择文件…")).clicked() {
                                if let Some(file) = (if kind == "cms" {
                                    rfd::FileDialog::new().add_filter("CMS JSON", &["json"])
                                } else {
                                    rfd::FileDialog::new()
                                        .add_filter("CatPaw JS", &["zip", "js", "cjs", "md5"])
                                })
                                .pick_file()
                                {
                                    if file.extension().is_some_and(|s|s.eq_ignore_ascii_case("zip")) {
                                        match subscription_io::import(&file, source) {
                                            Ok(true) => { *changed = true; *reload = true; }
                                            Ok(false) => {}
                                            Err(error) => self.error = error,
                                        }
                                    } else {
                                        source.source = file.to_string_lossy().into_owned();
                                        *changed = true;
                                        *reload = true;
                                    }
                                }
                            }
                            if ui
                                .add_enabled(source.enabled, egui::Button::new(tr("刷新订阅")))
                                .clicked()
                            {
                                *refresh = Some(Some(source.id.clone()));
                            }
                            if ui.add_enabled(!source.source.trim().is_empty(), egui::Button::new(tr("导出订阅"))).clicked() {
                                if let Err(error) = subscription_io::export(&self.project_path, source, &self.doc.site_cache) {
                                    self.error = error;
                                }
                            }
                            if ui.button(tr("删除")).clicked() {
                                *remove = Some(source.id.clone());
                            }
                            if let Some(service) =
                                self.services.get(&subscriptions::service_key(source))
                            {
                                ui.hyperlink_to(
                                    tr("源配置中心"),
                                    format!("{}/website", service._inner.base()),
                                );
                            }
                        });

                    });
                    if !source.source.trim().is_empty()
                        && !subscriptions::valid_source(kind, &source.source)
                    {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            tr(if kind == "cms" {
                                "请输入 HTTP/HTTPS CMS 地址或本地 JSON 文件"
                            } else {
                                "请输入 HTTP/HTTPS 地址或有效的本地 JS 文件"
                            }),
                        );
                    }
                    if let Some(status) = self.subscription_status.get(&source.id) {
                        if status != tr("已加载") && status != "已加载" { ui.weak(status); }
                    }
                })
            });
        }
    }

    pub(super) fn station_settings(&mut self, ui: &mut egui::Ui, path: &Path, busy: bool) {
        egui::ScrollArea::vertical()
            .id_salt("utv_station_management")
            .auto_shrink([false, false])
            .show(ui, |ui| {
            egui::Frame::group(ui.style()).inner_margin(12).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let title_width=ui.painter().layout_no_wrap(tr("站点管理").to_owned(),egui::TextStyle::Heading.resolve(ui.style()),ui.visuals().text_color()).size().x;
                    let gap=ui.spacing().item_spacing.x;
                    let search_width=(ui.available_width()-title_width-gap).clamp(40.0,280.0);
                    ui.add_space(((ui.available_width()-title_width-gap-search_width)/2.0).max(0.0));
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.heading(tr("站点管理"));
                        ui.add(egui::TextEdit::singleline(&mut self.settings_filter)
                            .hint_text(tr("搜索站点")).desired_width(search_width));
                    });
                });
                ui.add_space(6.0);
                let visible:Vec<_>=self.all_sites.iter().filter_map(|site| {
                    let name=self.doc.subscriptions.iter().find(|source|source.id==site.subscription)
                        .map(|source|source.name.as_str()).unwrap_or("");
                    (site_match(&site.name,&self.settings_filter).is_some()
                        ||site_match(&site.key,&self.settings_filter).is_some()
                        ||site_match(name,&self.settings_filter).is_some()).then_some((site,name))
                }).collect();
                let columns=((ui.available_width()+16.0)/356.0).floor().clamp(1.0,4.0) as usize;
                let rows=visible.len().div_ceil(columns).max(1);
                let mut toggles=Vec::new();
                ui.columns(columns, |uis| {
                    for (column,ui) in uis.iter_mut().enumerate() {
                        let width=ui.available_width();
                        let source_width=(width*0.3).clamp(40.0,110.0);
                        let enabled_width=34.0;
                        let name_width=(width-enabled_width-source_width-ui.spacing().item_spacing.x*2.0).max(20.0);
                        let height=ui.spacing().interact_size.y;
                        egui::Grid::new(("utv_station_settings",column)).striped(true).min_col_width(0.0).show(ui, |ui| {
                            for (label,width) in [("启用",enabled_width),("名称",name_width),("订阅来源",source_width)] {
                                ui.add_sized([width,height],egui::Label::new(egui::RichText::new(tr(label)).strong()).truncate());
                            }
                            ui.end_row();
                            for (site,name) in visible.iter().skip(column*rows).take(rows) {
                                let mut enabled=site.enabled;
                                if ui.add_enabled_ui(!busy, |ui|ui.add_sized([enabled_width,height],egui::Checkbox::without_text(&mut enabled))).inner.changed() {
                                    toggles.push((site.key.clone(),enabled));
                                }
                                ui.add_sized([name_width,height],egui::Label::new(&site.name).truncate()).on_hover_text(&site.name);
                                ui.add_sized([source_width,height],egui::Label::new(*name).truncate()).on_hover_text(*name);
                                ui.end_row();
                            }
                        });
                    }
                });
                if !toggles.is_empty(){
                    for (key,enabled) in toggles {
                        self.doc.site_enabled.insert(key.clone(),enabled);
                        if let Some(site)=self.all_sites.iter_mut().find(|site|site.key==key){site.enabled=enabled;}
                    }
                    self.aggregate.close();self.detail_tab=None;self.sites=self.all_sites.iter().filter(|site|site.enabled).cloned().collect();
                    if !self.sites.iter().any(|site|site.key==self.doc.site){
                        self.doc.site=self.sites.first().map(|site|site.key.clone()).unwrap_or_default();self.category.clear();self.page=1;self.search=false;self.list.clear();self.browse_return=Some(self.state());
                        if !self.sites.is_empty(){self.content(ui.ctx(),true);}
                    }
                    self.persist(path);
                }
            });
        });
    }

    pub(super) fn settings(&mut self, ui: &mut egui::Ui, path: &Path, busy: bool) {
        let mut changed = false;
        let mut reload = false;
        let mut refresh = None;
        let mut remove = None;
        egui::ScrollArea::vertical().id_salt("utv_settings").show(ui,|ui|{
            egui::Frame::group(ui.style()).inner_margin(12).show(ui,|ui|{
                if ui.checkbox(&mut self.doc.auto_switch_lines,tr("播放失败自动换线")).changed(){
                    episodes::auto_switch_setting(ui.ctx(),path,self.doc.auto_switch_lines);changed=true;
                }
                ui.weak(tr("默认开启；失败时尝试同一影片的其他线路，保持对应集数。"));
                ui.horizontal(|ui| {
                    ui.label(tr("批量缓存线程数"));
                    self.doc.batch_threads=self.doc.batch_threads.clamp(1,8);
                    egui::ComboBox::from_id_salt("batch_threads").width(56.0)
                        .selected_text(self.doc.batch_threads.to_string()).show_ui(ui,|ui|{
                            for n in 1..=8 {
                                if ui.selectable_value(&mut self.doc.batch_threads,n,n.to_string()).changed(){
                                    episodes::batch_setting(ui.ctx(),path,n);
                                    changed=true;
                                }
                            }
                        });
                });
            });
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).inner_margin(12).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    changed |= ui.checkbox(&mut self.doc.auto_refresh,tr("自动更新")).changed();
                    ui.add_enabled_ui(self.doc.auto_refresh,|ui|{
                        ui.horizontal(|ui|{
                            ui.label(tr("每"));
                            changed |= ui.add(egui::DragValue::new(&mut self.doc.refresh_hours).range(1..=u32::MAX)).changed();
                            ui.label(tr("小时更新一次"));
                        });
                    });
                    if ui.add_enabled(!busy,egui::Button::new(tr("刷新全部订阅"))).clicked(){refresh=Some(None);}
                });
                ui.weak(tr("优先使用订阅缓存，关闭自动更新后可手动刷新。"));
            });
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).inner_margin(12).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    ui.heading("CatPaw JS");
                    self.import_subscription(ui,busy,"catpaw",&mut changed,&mut reload);
                    if ui.add_enabled(!busy&&self.doc.subscriptions.len()<16,egui::Button::new(tr("添加订阅"))).clicked(){
                        self.doc.subscriptions.push(subscriptions::Subscription::blank());changed=true;
                    }
                });
                ui.weak(tr("启用的订阅合并浏览和搜索；修改自动保存。"));
                self.subscription_rows(ui,busy,"catpaw",&mut changed,&mut reload,&mut refresh,&mut remove);
                if !self.doc.subscriptions.iter().any(|source|source.enabled){ui.weak(tr("所有订阅均已禁用"));}
            });
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).inner_margin(12).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    ui.heading("CMS / JSON");
                    self.import_subscription(ui,busy,"cms",&mut changed,&mut reload);
                    if ui.add_enabled(!busy&&self.doc.subscriptions.len()<16,egui::Button::new(tr("添加站点或 JSON"))).clicked(){let mut source=subscriptions::Subscription::blank();source.kind="cms".into();self.doc.subscriptions.push(source);changed=true;}
                });
                ui.weak(tr("支持 JSON CMS 和多站点 JSON；播放支持 JSON 解析与 WebView2 网页嗅探，不执行 JAR/DEX。"));
                self.subscription_rows(ui,busy,"cms",&mut changed,&mut reload,&mut refresh,&mut remove);
            });
            ui.add_space(8.0);
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).inner_margin(12).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    ui.label(tr("首页／推荐页数据来源"));
                    let old=self.doc.recommendation_source.clone();
                    let label=if old.is_empty(){tr("自动（优先豆瓣）").to_owned()}else if old=="@current"{tr("跟随当前站点").to_owned()}else{self.sites.iter().find(|site|site.key==old).map(|site|site.name.clone()).unwrap_or_else(||tr("来源不可用，回退当前站点").to_owned())};
                    ui.add_enabled_ui(!busy,|ui|egui::ComboBox::from_id_salt("recommendation_source").selected_text(label).width(220.0).show_ui(ui,|ui|{
                        ui.selectable_value(&mut self.doc.recommendation_source,String::new(),tr("自动（优先豆瓣）"));
                        ui.selectable_value(&mut self.doc.recommendation_source,"@current".into(),tr("跟随当前站点"));
                        for site in &self.sites{ui.selectable_value(&mut self.doc.recommendation_source,site.key.clone(),&site.name);}
                    }));
                    if old!=self.doc.recommendation_source{changed=true;self.suggestions.reset();self.recommendation_reload=true;}
                });
                ui.weak(tr("首页推荐与搜索热门共用来源，播放站点和分类独立。"));
            });
            ui.add_space(8.0);
            if let Some(error) = crate::node_component::card(ui, busy, tr("支持 CatPaw JS 订阅及播放地址解析；安卓 JAR 和普通 JS Spider 暂不支持。")) { self.error = error; }
        });
        if let Some(id) = remove {
            self.doc.subscriptions.retain(|source| source.id != id);
            changed = true;
            reload = true;
        }
        if changed {
            if reload {subscriptions::prune_times(&mut self.doc);}
            self.persist(path);
        }
        if reload {
            self.pending = None;
            self.more = None;
            self.aggregate.close();
            let enabled: HashMap<_, _> = self
                .doc
                .subscriptions
                .iter()
                .filter(|source| source.enabled)
                .map(|source| (source.id.as_str(), source.source.as_str()))
                .collect();
            self.sites.retain(|site| {
                enabled
                    .get(site.subscription.as_str())
                    .is_some_and(|source| *source == site.source_url)
            });
            self.all_sites.retain(|site| {
                enabled
                    .get(site.subscription.as_str())
                    .is_some_and(|source| *source == site.source_url)
            });
            if !self.sites.iter().any(|site| site.key == self.doc.site) {
                self.list.clear();
                self.detail_tab = None;
            }
            self.settings_reload =
                Some(std::time::Instant::now() + std::time::Duration::from_millis(500));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
        if let Some(source) = refresh {
            self.start_subscriptions(ui.ctx(), path, source);
        }
    }
}
