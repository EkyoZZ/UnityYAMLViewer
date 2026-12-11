use std::{path::{Path, PathBuf}, sync::{mpsc,Arc,atomic::{AtomicBool,Ordering}}};
use eframe::egui;
use crate::localization::tr;

// Display only: filesystem operations and cache keys keep the original path.
fn display_path(path:&Path)->String{
    let text=path.to_string_lossy();
    if let Some(rest)=text.strip_prefix(r"\\?\"){
        if rest.get(..4).is_some_and(|prefix|prefix.eq_ignore_ascii_case(r"UNC\")){return format!(r"\\{}",&rest[4..]);}
        let bytes=rest.as_bytes();
        if bytes.len()>=3&&bytes[0].is_ascii_alphabetic()&&bytes[1]==b':'&&matches!(bytes[2],b'\\'|b'/'){return rest.to_owned();}
    }
    text.into_owned()
}

#[path = "folder_gallery.rs"]
mod gallery;
#[path = "folder_prefab_preview.rs"]
mod prefab_preview;

#[derive(Default)]
pub struct FolderBrowser {
    gallery: gallery::Gallery,
    thumbnails: bool,
    gallery_active: bool,
    saved_thumbnails: bool,
    include_subdirectories: bool,
    saved_include_subdirectories: bool,
    roots: Vec<Node>,
    saved: Vec<SavedRoot>,
    save_error: Option<String>,
    locate_root: Option<PathBuf>,
    tree_selected_directory: Option<PathBuf>,
    filter:String,
    rows:Vec<Row>,
    rows_valid:bool,
    rows_filter:String,
    pending_routes:Vec<Vec<usize>>,
    index:Option<IndexJob>,
    indexed:Option<Vec<IndexedFile>>,
    scan_errors:usize,
}

#[derive(Clone)]
enum Row{Node{route:Vec<usize>,depth:usize},Status{depth:usize,text:String},File{root:usize,path:PathBuf,label:String}}
struct IndexedFile{root:usize,path:PathBuf,name:String,label:String}
struct IndexJob{cancel:Arc<AtomicBool>,receiver:mpsc::Receiver<(Vec<IndexedFile>,usize)>}
impl Drop for IndexJob{fn drop(&mut self){self.cancel.store(true,Ordering::Relaxed);}}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn removing_last_root_disables_gallery_and_clears_directory_selection(){
        let mut browser=FolderBrowser::default();browser.thumbnails=true;browser.gallery_active=true;
        browser.gallery.selected=Some((0,"removed".into()));browser.tree_selected_directory=Some("removed".into());
        browser.close_empty_browser();
        assert!(!browser.gallery_enabled());assert!(!browser.gallery_active());
        assert!(browser.gallery.selected.is_none());assert!(browser.tree_selected_directory.is_none());
    }
    #[test]
    fn closing_gallery_reveals_and_selects_current_directory_in_full_tree(){
        let path=PathBuf::from("root/sub");
        let mut root=Node::new("root".into(),true);
        let mut child=Node::new(path.clone(),true);child.children=Some(Vec::new());
        root.children=Some(vec![child]);
        let mut browser=FolderBrowser::default();browser.roots.push(root);
        browser.set_gallery_enabled(true);browser.gallery.selected=Some((0,path.clone()));
        browser.filter="old query".into();browser.set_gallery_enabled(false);
        assert_eq!(browser.tree_selected_directory,Some(path.clone()));
        assert!(browser.filter.is_empty());
        assert_eq!(browser.reveal_gallery_directory(&egui::Context::default()),Some(path));
        assert_eq!(browser.roots[0].expanded,Some(true));
        assert_eq!(browser.roots[0].children.as_ref().unwrap()[0].expanded,Some(true));
    }
    #[test]
    fn extended_paths_are_simplified_only_for_display(){
        let path=PathBuf::from(r"\\?\C:\资源\effect.prefab");
        assert_eq!(display_path(&path),r"C:\资源\effect.prefab");assert_eq!(path.to_string_lossy(),r"\\?\C:\资源\effect.prefab");
        assert_eq!(display_path(Path::new(r"\\?\UNC\server\share\file.png")),r"\\server\share\file.png");
        assert_eq!(display_path(Path::new(r"\\server\share\file.png")),r"\\server\share\file.png");
        assert_eq!(display_path(Path::new(r"\\?\Volume{unknown}\file")),r"\\?\Volume{unknown}\file");
    }
    #[test]
    fn pinned_gallery_is_enabled_independently_of_selected_file_and_keeps_browsing_state(){
        let mut root=Node::new("Effect".into(),true);root.expanded=Some(true);root.children=Some(vec![Node::new("Effect/a.prefab".into(),false)]);
        let mut browser=FolderBrowser{roots:vec![root],..Default::default()};
        browser.gallery.selected=Some((0,"Effect".into()));browser.include_subdirectories=true;
        browser.set_gallery_enabled(true);assert!(browser.gallery_enabled()&&browser.gallery_active());
        browser.deactivate_gallery();assert!(browser.gallery_enabled()&&!browser.gallery_active());
        browser.prepare_rows(&egui::Context::default());assert!(matches!(&browser.rows[1],Row::Node{route,..}if route==&vec![0,0]));
        browser.filter="saved query".into();browser.activate_gallery();assert_eq!(browser.filter,"saved query");assert!(browser.include_subdirectories);assert_eq!(browser.gallery.selected,Some((0,"Effect".into())));
        browser.set_gallery_enabled(false);assert!(!browser.gallery_enabled()&&!browser.gallery_active());assert!(browser.filter.is_empty());
    }
    #[test]
    fn folder_sidebar_no_longer_allocates_a_second_masonry_panel(){
        let mut root=Node::new("Effect".into(),true);root.children=Some(Vec::new());
        let mut browser=FolderBrowser{roots:vec![root],saved:vec![SavedRoot{path:"Effect".into(),ignored:String::new()}],..Default::default()};
        browser.set_gallery_enabled(true);browser.saved_thumbnails=true;
        let ctx=egui::Context::default();let mut remaining=0.;let mut width=Some(230.);
        let _=crate::egui_compat::run_headless(&ctx,egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1000.,700.))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{browser.show(ui,None,&mut width);remaining=ui.available_width();});});
        assert!(remaining>650.,"Gallery split still consumed the content area: {remaining}");
    }
    #[test]
    fn filename_filter_matches_substrings_unicode_terms_and_restores_tree(){
        assert!(filename_matches("board_item_create_effect.prefab","create effect"));
        assert!(filename_matches("蝴蝶粒子特效.prefab","蝴蝶 特效"));
        assert!(!filename_matches("蝴蝶粒子特效.prefab","蝴粒效"));
        assert!(!filename_matches("board_item_create_effect.prefab","boat"));
        assert!(filename_matches("chessactor_boat_01_water_effect.prefab","boat"));
        assert!(!filename_matches("board_item_create_effect.prefab","water"));
        let mut root=Node::new(PathBuf::from("Effect"),true);root.expanded=Some(true);
        root.children=Some(vec![Node::new(PathBuf::from("Effect/a.prefab"),false),Node::new(PathBuf::from("Effect/b.meta"),false)]);
        root.ignored="*.meta".into();
        let mut browser=FolderBrowser{roots:vec![root],..Default::default()};
        let ctx=egui::Context::default();browser.prepare_rows(&ctx);assert_eq!(browser.rows.len(),2);
        browser.indexed=Some(vec![
            IndexedFile{root:0,path:"Effect/sub/water.prefab".into(),name:"water.prefab".into(),label:"sub/water.prefab".into()},
            IndexedFile{root:0,path:"Effect/board_item.prefab".into(),name:"board_item.prefab".into(),label:"board_item.prefab".into()},
            IndexedFile{root:0,path:"Effect/chessactor_boat.prefab".into(),name:"chessactor_boat.prefab".into(),label:"chessactor_boat.prefab".into()},
        ]);
        browser.filter="WATER".into();browser.prepare_rows(&ctx);
        assert!(matches!(&browser.rows[1],Row::File{label,..} if label=="sub/water.prefab"));
        browser.filter="boat".into();browser.prepare_rows(&ctx);assert_eq!(browser.rows.len(),2);
        assert!(matches!(&browser.rows[1],Row::File{label,..} if label=="chessactor_boat.prefab"));
        browser.filter.clear();browser.prepare_rows(&ctx);
        assert!(matches!(&browser.rows[1],Row::Node{route,..} if route.as_slice()==[0,0]));
        assert_eq!(browser.roots[0].expanded,Some(true));
        assert_eq!(browser.roots[0].children.as_ref().unwrap().len(),2);
    }
    #[test]
    fn large_directory_reuses_cached_rows_between_frames(){
        let mut root=Node::new(PathBuf::from("Effect"),true);
        root.children=Some((0..20000).map(|i|Node::new(PathBuf::from(format!("Effect/{i}.prefab")),false)).collect());
        let mut browser=FolderBrowser{roots:vec![root],..Default::default()};
        let ctx=egui::Context::default();browser.prepare_rows(&ctx);assert_eq!(browser.rows.len(),20001);
        let pointer=browser.rows.as_ptr();browser.prepare_rows(&ctx);assert_eq!(browser.rows.as_ptr(),pointer);
        browser.roots[0].expanded=Some(false);browser.rows_valid=false;browser.prepare_rows(&ctx);assert_eq!(browser.rows.len(),1);
    }
    #[test]
    fn virtual_list_does_not_expand_the_directory_panel(){
        let mut root=Node::new(PathBuf::from("Effect"),true);
        root.children=Some((0..100).map(|i|Node::new(PathBuf::from(format!("Effect/very_long_particle_filename_for_panel_width_regression_{i}.prefab")),false)).collect());
        let mut browser=FolderBrowser{roots:vec![root],saved:vec![SavedRoot{path:"Effect".into(),ignored:String::new()}],..Default::default()};
        let ctx=egui::Context::default();let mut width=Some(230.);
        ctx.global_style_mut(|style|{style.visuals.widgets.inactive.bg_stroke=egui::Stroke::new(1.,egui::Color32::GRAY);style.visuals.selection.stroke=egui::Stroke::new(1.,egui::Color32::WHITE);});
        for _ in 0..100{
            let input=egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1000.,700.))),..Default::default()};
            let _=crate::egui_compat::run_headless(&ctx,input,|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{browser.show(ui,None,&mut width);});});
        }
        assert!(width.unwrap()<=235.,"Directory panel unexpectedly widened to {width:?}");
    }
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct SavedRoot {
    path: PathBuf,
    #[serde(default)]
    ignored: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SavedBrowser {
    roots: Vec<SavedRoot>,
    #[serde(default)]
    thumbnails: bool,
    #[serde(default)]
    include_subdirectories: bool,
}

fn config_path() -> Option<PathBuf> {
    crate::last_open_dir_config_path().map(|path| path.with_file_name("folder_browser.json"))
}

struct Node {
    path: PathBuf,
    directory: bool,
    children: Option<Vec<Node>>,
    pending: Option<mpsc::Receiver<Result<Vec<Node>, String>>>,
    error: Option<String>,
    ignored: String,
    expanded:Option<bool>,
}

fn filename_matches(name:&str,query:&str)->bool{
    query.split_whitespace().all(|word|name.contains(word))
}
fn rules(text:&str)->Vec<String>{text.split([';',',','\n']).map(str::trim).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn ignored_file(path:&Path,ignored:&[String])->bool{let name=path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();ignored.iter().any(|rule|wildcard_matches(rule,&name))}
fn node_at<'a>(roots:&'a mut [Node],route:&[usize])->Option<&'a mut Node>{let (&first,tail)=route.split_first()?;let node=roots.get_mut(first)?;if tail.is_empty(){Some(node)}else{node_at(node.children.as_mut()?,tail)}}
fn flatten(node:&mut Node,route:&mut Vec<usize>,depth:usize,ignored:&[String],ctx:&egui::Context,rows:&mut Vec<Row>,pending:&mut Vec<Vec<usize>>){
    if !node.directory&&ignored_file(&node.path,ignored){return;}
    rows.push(Row::Node{route:route.clone(),depth});
    if !node.directory||!node.expanded.unwrap_or(depth==0){return;}
    node.poll(ctx);
    if node.pending.is_some(){pending.push(route.clone());}
    if let Some(children)=&mut node.children{
        if children.is_empty(){rows.push(Row::Status{depth:depth+1,text:tr("空目录").into()});}
        for (index,child) in children.iter_mut().enumerate(){route.push(index);flatten(child,route,depth+1,ignored,ctx,rows,pending);route.pop();}
    }else{rows.push(Row::Status{depth:depth+1,text:if node.error.is_some(){tr("目录扫描失败")}else{tr("正在扫描目录…")}.into()});}
}

impl Node {
    fn poll(&mut self,ctx:&egui::Context)->bool{
        let mut changed=false;
        if let Some(receiver)=&self.pending{
            match receiver.try_recv(){
                Ok(result)=>{self.pending=None;changed=true;match result{Ok(children)=>self.children=Some(children),Err(error)=>self.error=Some(error)}},
                Err(mpsc::TryRecvError::Disconnected)=>{self.pending=None;self.error=Some(tr("目录扫描失败").into());changed=true;},
                Err(mpsc::TryRecvError::Empty)=>{},
            }
        }
        if self.children.is_none()&&self.pending.is_none()&&self.error.is_none(){
            let (sender,receiver)=mpsc::channel();self.pending=Some(receiver);let path=self.path.clone();let ctx=ctx.clone();
            std::thread::spawn(move||{let _=sender.send(read_directory(&path));ctx.request_repaint();});
        }
        changed
    }
    fn new(path: PathBuf, directory: bool) -> Self {
        Self { path, directory, children: None, pending: None, error: None, ignored: String::new(),expanded:None }
    }

    fn show_row(&mut self,ui:&mut egui::Ui,active:Option<&Path>,open:&mut Option<PathBuf>,depth:usize,height:f32,filtering:bool,select_directory:bool)->(bool,bool){
        let root=depth==0;
        let icon_size=ui.text_style_height(&egui::TextStyle::Button);
        let settings_width=if root{icon_size+ui.spacing().item_spacing.x}else{0.};
        let name=self.path.file_name().unwrap_or(self.path.as_os_str()).to_string_lossy();
        let mut changed=false;
        let root_background=root.then(||(ui.painter().add(egui::Shape::Noop),ui.available_rect_before_wrap()));
        let response=ui.horizontal(|ui|{
            ui.spacing_mut().item_spacing.x=2.;
            if self.directory{
                let expanded=self.expanded.get_or_insert(root);
                let arrow=ui.add_enabled(!filtering,egui::Button::new("").frame(false).min_size(egui::vec2(14.,height)));
                arrow.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,ui.is_enabled()&&!filtering,tr(if *expanded||filtering{"收起"}else{"展开"})));
                let side=if root{10.}else{8.};
                let icon_rect=egui::Rect::from_center_size(arrow.rect.center(),egui::Vec2::splat(side));
                crate::icons::paint(ui,if *expanded||filtering{crate::icons::Icon::TriangleDown}else{crate::icons::Icon::TriangleRight},icon_rect,ui.style().interact(&arrow).fg_stroke.color);
                if arrow.clicked(){*expanded=!*expanded;changed=true;}
            }else if depth>1{ui.add_space(16.);}
            let response=ui.add_sized([(ui.available_width()-settings_width).max(1.),height],egui::Button::selectable(active==Some(self.path.as_path()),"").left_text(name.into_owned()).wrap_mode(egui::TextWrapMode::Truncate));
            if response.clicked(){if self.directory&&!select_directory{if !filtering{let expanded=self.expanded.get_or_insert(root);*expanded=!*expanded;changed=true;}}else{*open=Some(self.path.clone());}}
            response.on_hover_text(display_path(&self.path))
        }).inner;
        if let Some((shape,bounds))=root_background{
            let row=egui::Rect::from_min_max(egui::pos2(bounds.left(),response.rect.top()),egui::pos2(bounds.right(),response.rect.bottom()));
            ui.painter().set(shape,egui::Shape::rect_filled(row,3.,if ui.visuals().dark_mode{egui::Color32::from_white_alpha(14)}else{egui::Color32::from_black_alpha(12)}));
        }
        let mut remove = false;
        if root {
            response.context_menu(|ui| {crate::theme::menu_no_wrap(ui); remove |= self.settings_ui(ui); });
            let rect = egui::Rect::from_center_size(
                egui::pos2(response.rect.right() + ui.spacing().item_spacing.x + icon_size / 2.0, response.rect.center().y),
                egui::Vec2::splat(icon_size));
            let id = ui.make_persistent_id(("root_folder_settings", &self.path));
            let button = ui.interact(rect, id, egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tr("忽略显示的文件"));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tr("忽略显示的文件")));
            let visuals = ui.style().interact(&button);
            if button.hovered() || button.is_pointer_button_down_on() {
                ui.painter().rect_filled(rect, 2.0, visuals.bg_fill);
            }
            let glyph_rect = rect.shrink(1.0 / ui.pixels_per_point());
            crate::icons::paint_small_gear(ui, glyph_rect, visuals.fg_stroke.color);
            ui.expand_to_include_rect(rect);
            let popup_id = id.with("popup");
            if button.clicked() { egui::Popup::toggle_id(ui.ctx(), popup_id); }
            crate::egui_compat::popup_below_widget(ui, popup_id, &button, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                if self.settings_ui(ui) {
                    remove = true;
                    egui::Popup::close_all(ui.ctx());
                }
            });
        }
        (remove,changed)
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) -> bool {
                ui.set_max_width(360.0);
                ui.label(tr("忽略显示的文件"));
                ui.add(egui::TextEdit::singleline(&mut self.ignored)
                    .hint_text(egui::RichText::new(tr("示例: *.meta;*.tmp")).color(egui::Color32::GRAY))
                    .desired_width(240.0));
                ui.add(egui::Label::new(egui::RichText::new(tr("支持 * 和 ?，多个规则用分号分隔。应用于该根目录及其所有子目录，不影响其他根目录；仅隐藏文件，不删除文件。自动保存，重启后恢复。")).small()).wrap());
                ui.separator();
                let remove = ui.button(tr("从目录浏览中移除该目录")).clicked();
                if remove { ui.close(); }
                remove
    }
}

// Wildcard matching with backtracking to the most recent star.
fn wildcard_matches(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    let (mut p, mut n) = (0, 0);
    let mut star = None;
    let mut retry = 0;
    while n < name.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == name[n]) {
            p += 1;
            n += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            p += 1;
            retry = n;
        } else if let Some(position) = star {
            retry += 1;
            n = retry;
            p = position + 1;
        } else { return false; }
    }
    while p < pattern.len() && pattern[p] == '*' { p += 1; }
    p == pattern.len()
}

fn read_directory(path: &Path) -> Result<Vec<Node>, String> {
    let mut children = Vec::new();
    for entry in std::fs::read_dir(path).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        // Do not follow links or junctions into cycles or outside the chosen tree.
        if kind.is_symlink() { continue; }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if entry.metadata().map_err(|error| error.to_string())?.file_attributes() & 0x400 != 0 { continue; }
        }
        if kind.is_dir() || kind.is_file() {
            children.push(Node::new(entry.path(), kind.is_dir()));
        }
    }
    children.sort_by_cached_key(|node| (!node.directory, node.path.file_name().unwrap_or_default().to_string_lossy().to_lowercase()));
    Ok(children)
}

impl FolderBrowser {
    fn invalidate_rows(&mut self){self.rows_valid=false;self.pending_routes.clear();self.index=None;self.indexed=None;self.scan_errors=0;}
    fn prepare_rows(&mut self,ctx:&egui::Context){
        for route in std::mem::take(&mut self.pending_routes){if let Some(node)=node_at(&mut self.roots,&route){if node.poll(ctx){self.rows_valid=false;}if node.pending.is_some(){self.pending_routes.push(route);}}}
        if !self.filter.trim().is_empty()&&self.indexed.is_none()&&self.index.is_none(){
            let roots:Vec<_>=self.roots.iter().map(|root|(root.path.clone(),rules(&root.ignored))).collect();let (sender,receiver)=mpsc::channel();let cancel=Arc::new(AtomicBool::new(false));let worker_cancel=cancel.clone();let ctx=ctx.clone();
            self.index=Some(IndexJob{cancel,receiver});
            std::thread::spawn(move||{
                let mut files=Vec::new();let mut errors=0;
                for (root,(path,ignored)) in roots.into_iter().enumerate(){let mut stack=vec![path.clone()];while let Some(directory)=stack.pop(){
                    if worker_cancel.load(Ordering::Relaxed){return;}
                    match read_directory(&directory){Ok(children)=>for node in children{if worker_cancel.load(Ordering::Relaxed){return;}if node.directory{stack.push(node.path);}else if !ignored_file(&node.path,&ignored){let label=node.path.strip_prefix(&path).unwrap_or(&node.path).display().to_string();let name=node.path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();files.push(IndexedFile{root,path:node.path,name,label});}},Err(_)=>errors+=1}
                }}
                files.sort_by_cached_key(|file|(file.root,file.label.to_lowercase()));
                if !worker_cancel.load(Ordering::Relaxed){let _=sender.send((files,errors));ctx.request_repaint();}
            });
        }
        if let Some(job)=&self.index{match job.receiver.try_recv(){Ok((files,errors))=>{self.indexed=Some(files);self.scan_errors=errors;self.index=None;self.rows_valid=false;},Err(mpsc::TryRecvError::Disconnected)=>{self.index=None;self.indexed=Some(Vec::new());self.scan_errors+=1;self.rows_valid=false;},Err(mpsc::TryRecvError::Empty)=>{}}}
        if self.rows_filter!=self.filter{self.rows_valid=false;}
        if self.rows_valid{return;}
        self.rows.clear();self.rows_filter=self.filter.clone();
        if self.filter.trim().is_empty(){
            self.pending_routes.clear();
            for (index,root) in self.roots.iter_mut().enumerate(){let ignored=rules(&root.ignored);flatten(root,&mut vec![index],0,&ignored,ctx,&mut self.rows,&mut self.pending_routes);}
        }else if let Some(files)=&self.indexed{
            let query=self.filter.to_lowercase();let mut last_root=None;
            for file in files.iter().filter(|file|filename_matches(&file.name,&query)){
                if last_root!=Some(file.root){self.rows.push(Row::Node{route:vec![file.root],depth:0});last_root=Some(file.root);}
                self.rows.push(Row::File{root:file.root,path:file.path.clone(),label:file.label.clone()});
            }
            if self.rows.is_empty(){self.rows.push(Row::Status{depth:0,text:tr("没有匹配的文件").into()});}
            if self.scan_errors>0{self.rows.push(Row::Status{depth:0,text:tr("部分目录无法读取，请刷新重试").into()});}
        }else{self.rows.push(Row::Status{depth:0,text:tr("正在扫描目录…").into()});}
        self.rows_valid=true;
    }
    pub fn load() -> Self {
        let config = config_path().and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<SavedBrowser>(&bytes).ok().or_else(||
                serde_json::from_slice::<Vec<SavedRoot>>(&bytes).ok().map(|roots| SavedBrowser { roots, thumbnails: false, include_subdirectories: false })));
        let SavedBrowser { roots: saved, thumbnails, include_subdirectories } = config.unwrap_or(SavedBrowser { roots: Vec::new(), thumbnails: false, include_subdirectories: false });
        let mut browser = Self::default();
        browser.thumbnails = thumbnails;
        browser.gallery_active = thumbnails;
        browser.saved_thumbnails = thumbnails;
        browser.include_subdirectories = include_subdirectories;
        browser.saved_include_subdirectories = include_subdirectories;
        for entry in &saved {
            if browser.roots.iter().any(|root| root.path == entry.path) { continue; }
            let mut node = Node::new(entry.path.clone(), true);
            node.ignored = entry.ignored.clone();
            browser.roots.push(node);
        }
        browser.saved = saved;
        browser.close_empty_browser();
        browser
    }

    fn persist_if_changed(&mut self) {
        let current: Vec<SavedRoot> = self.roots.iter().map(|root| SavedRoot {
            path: root.path.clone(), ignored: root.ignored.clone(),
        }).collect();
        if current == self.saved && self.thumbnails == self.saved_thumbnails && self.include_subdirectories == self.saved_include_subdirectories { return; }
        let result = (|| -> Result<(), String> {
            let path = config_path().ok_or_else(|| "Application settings directory unavailable".to_owned())?;
            if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
            let bytes = serde_json::to_vec_pretty(&SavedBrowser { roots: current.clone(), thumbnails: self.thumbnails, include_subdirectories: self.include_subdirectories }).map_err(|error| error.to_string())?;
            let temporary = path.with_extension("json.tmp");
            std::fs::write(&temporary, bytes).map_err(|error| error.to_string())?;
            std::fs::rename(&temporary, &path).map_err(|error| error.to_string())?;
            Ok(())
        })();
        if current != self.saved { self.invalidate_rows(); self.gallery.invalidate_listing(); }
        self.saved = current;
        self.saved_thumbnails = self.thumbnails;
        self.saved_include_subdirectories = self.include_subdirectories;
        self.save_error = result.err();
    }

    pub fn take_save_error(&mut self) -> Option<String> { self.save_error.take() }

    pub fn add(&mut self, path: PathBuf) -> PathBuf {
        let path = std::fs::canonicalize(&path).unwrap_or(path);
        if !self.roots.iter().any(|root| root.path == path) {
            self.roots.push(Node::new(path.clone(), true));
            self.persist_if_changed();
        }
        self.filter.clear();self.rows_valid=false;
        self.locate_root = Some(path.clone());
        self.gallery.selected = self.roots.iter().position(|root| root.path == path).map(|i| (i,path.clone()));
        if self.thumbnails {self.gallery_active=true;}
        path
    }

    pub fn show(&mut self, root_ui: &mut egui::Ui, active: Option<&Path>, saved_width: &mut Option<f32>) -> Option<(PathBuf, PathBuf)> {
        let context = root_ui.ctx().clone();
        let ctx = &context;
        if self.roots.is_empty() {self.close_empty_browser();self.persist_if_changed();return None;}
        let locate_root = self.locate_root.take();
        let mut open = None;
        let mut remove = None;
        let width_limit = (ctx.content_rect().width() * 0.8).max(48.0);
        // Keep the scrollbar outside the panel divider's resize hit area.
        let divider_gap = (ctx.global_style().interaction.resize_grab_radius_side.ceil() + 1.0).clamp(1.0, 16.0) as i8;
        let frame = egui::Frame::side_top_panel(&ctx.global_style())
            .inner_margin(egui::Margin { left: 8, right: divider_gap, top: 2, bottom: 0 });
        let panel=crate::egui_compat::Panel::left("folder_browser_manual_width").default_width(saved_width.unwrap_or(230.0))
            .frame(frame)
            .min_width(48.0).max_width(width_limit).resizable(true).show(&mut *root_ui, |ui| {
            let font=egui::TextStyle::Button.resolve(ui.style());
            let color=ui.visuals().text_color();
            let title_width=ui.painter().layout_no_wrap(tr("目录").to_owned(),font.clone(),color).size().x;
            let label_width=ui.painter().layout_no_wrap(tr("瀑布流").to_owned(),font,color).size().x;
            let switch_width=ui.text_style_height(&egui::TextStyle::Button).clamp(14.,18.)*1.75;
            let narrow=ui.available_width()<title_width+label_width+switch_width+22.+16.;
            let layout=if narrow {egui::Layout::top_down(egui::Align::Center)} else {egui::Layout::left_to_right(egui::Align::Center)};
            let toolbar_height=if narrow {22.+ui.spacing().item_spacing.y+ui.text_style_height(&egui::TextStyle::Button).clamp(14.,18.)}else{24.};
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(),toolbar_height),layout,|ui| {
                ui.set_min_height(24.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                if !narrow {ui.strong(tr("目录"));}
                let refresh = {
                    let response = ui.add_sized([22.0, 22.0], egui::Button::new(""));
                    let center = response.rect.center();
                    let color = ui.style().interact(&response).fg_stroke.color;
                    let points: Vec<_> = (0..=20).map(|step| {
                        let angle = std::f32::consts::TAU * (0.10 + step as f32 * 0.8 / 20.0);
                        center + egui::vec2(angle.cos(), angle.sin()) * 6.0
                    }).collect();
                    let tip = points[0];
                    ui.painter().add(egui::Shape::line(points, egui::Stroke::new(1.3_f32, color)));
                    ui.painter().add(egui::Shape::convex_polygon(vec![tip + egui::vec2(-3.0, -1.0), tip + egui::vec2(3.0, -2.0), tip + egui::vec2(1.0, 4.0)], color, egui::Stroke::NONE));
                    response
                };
                if refresh.on_hover_text(tr("刷新目录")).clicked() {
                    self.gallery.refresh();
                    self.invalidate_rows();
                    for root in &mut self.roots {
                        root.children = None;
                        root.pending = None;
                        root.error = None;
                    }
                }
                let previous_mode = self.thumbnails;
                crate::theme::small_toggle_switch(ui,if narrow {""} else {tr("瀑布流")},&mut self.thumbnails).on_hover_text(tr("瀑布流"));
                if previous_mode != self.thumbnails {self.set_gallery_enabled(self.thumbnails);}
            });
            let width=ui.available_width();let input_id=ui.id().with("directory_filter");
            let frame=egui::Frame::NONE.fill(ui.visuals().extreme_bg_color)
                .stroke(if ui.memory(|m|m.has_focus(input_id)){ui.visuals().selection.stroke}else{ui.visuals().widgets.inactive.bg_stroke})
                .corner_radius(ui.visuals().widgets.inactive.corner_radius).inner_margin(egui::Margin::symmetric(4,2));
            let inner_width=(width-8.-frame.stroke.width*2.).max(1.);
            frame.show(ui,|ui|{ui.set_width(inner_width);ui.spacing_mut().item_spacing.x=1.;ui.horizontal(|ui|{
                let input=ui.add(egui::TextEdit::singleline(&mut self.filter).id(input_id).frame(egui::Frame::NONE).margin(egui::Margin::ZERO).hint_text(tr("关键词查找")).desired_width((inner_width-19.).max(1.)));
                if input.changed()&&self.thumbnails{self.gallery_active=true;}
                let clear=ui.add_enabled(!self.filter.is_empty(),egui::Button::new("").frame(false).min_size(egui::vec2(18.,18.)));
                crate::icons::paint(ui,crate::icons::Icon::Close,clear.rect.shrink(3.),ui.visuals().text_color());
                if clear.on_hover_text(tr("清除当前搜索")).clicked(){self.filter.clear();input.request_focus();if self.thumbnails{self.gallery_active=true;}}
            });});
            let filtering=!self.filter.trim().is_empty();let changed=self.rows_filter!=self.filter;
            if let Some(path)=&locate_root{if let Some(root)=self.roots.iter_mut().find(|root|&root.path==path){root.expanded=Some(true);self.rows_valid=false;}}
            if self.gallery_active() {
                if let Some(path) = &locate_root {
                    self.gallery.selected = self.roots.iter().position(|root| &root.path == path).map(|i| (i,path.clone()));
                }
                self.show_directory_tree(ui, &mut remove);
                return;
            }
            self.gallery.suspend_previews();
            let revealed_directory=self.reveal_gallery_directory(ctx);
            self.prepare_rows(ctx);
            ui.spacing_mut().scroll=egui::style::ScrollStyle::solid();
            let height=ui.spacing().interact_size.y.max(ui.text_style_height(&egui::TextStyle::Button)+ui.spacing().button_padding.y*2.);
            let locate=if let Some(path)=revealed_directory.as_ref() {
                self.rows.iter().position(|row|match row {Row::Node{route,..}=>node_at(&mut self.roots,route).is_some_and(|node|&node.path==path),_=>false})
            } else {locate_root.as_ref().and_then(|path|self.roots.iter().position(|root|&root.path==path))
                .and_then(|index|self.rows.iter().position(|row|matches!(row,Row::Node{route,..} if route.as_slice()==[index])))};
            let tree_active=self.tree_selected_directory.clone();
            let tree_active=tree_active.as_deref().or(active);
            let mut scroll=egui::ScrollArea::both().id_salt(("folder_tree_scroll",filtering)).auto_shrink([false,false]).min_scrolled_width(0.).max_height(ui.available_height());
            if let Some(row)=locate{scroll=scroll.vertical_scroll_offset(row as f32*(height+ui.spacing().item_spacing.y));}
            else if filtering&&changed{scroll=scroll.vertical_scroll_offset(0.);}
            let viewport_width=ui.available_width();
            scroll.show_rows(ui,height,self.rows.len(),|ui,range|{
                // Horizontal scrolling gives its content an unbounded width.
                // Full-row buttons must use the viewport, not that content width.
                ui.set_width(viewport_width.min(ui.clip_rect().width()));
                ui.style_mut().wrap_mode=Some(egui::TextWrapMode::Truncate);
                for index in range{match self.rows[index].clone(){
                    Row::Node{route,depth}=>{
                        let root=route[0];let root_path=self.roots[root].path.clone();
                        if let Some(node)=node_at(&mut self.roots,&route){
                            let id=node.path.clone();let mut selected_file=None;
                            let (removed,toggled)=ui.push_id(&id,|ui|ui.horizontal(|ui|{if depth>1{ui.add_space((depth-1) as f32*ui.spacing().indent);}node.show_row(ui,tree_active,&mut selected_file,depth,height,filtering,false)}).inner).inner;
                            if removed{remove=Some(root);}if toggled{self.rows_valid=false;}
                            if let Some(path)=selected_file{open=Some((path,root_path));}
                        }
                    },
                    Row::File{root,path,label}=>{ui.push_id(&path,|ui|{ui.horizontal(|ui|{
                        if ui.add_sized([ui.available_width().max(1.),height],egui::Button::selectable(active==Some(path.as_path()),"").left_text(label).wrap_mode(egui::TextWrapMode::Truncate)).on_hover_text(display_path(&path)).clicked(){open=Some((path.clone(),self.roots[root].path.clone()));}
                    });});},
                    Row::Status{depth,text}=>{ui.horizontal(|ui|{if depth>1{ui.add_space((depth-1) as f32*ui.spacing().indent);}ui.add_sized([ui.available_width().max(1.),height],egui::Label::new(text).truncate());});},
                }}
            });
        });
        if ctx.input(|input|input.viewport().minimized!=Some(true)&&input.viewport().fullscreen!=Some(true)){
            *saved_width=Some(panel.response.rect.width().round().clamp(48.0,width_limit));
        }
        if let Some(index) = remove {
            self.roots.remove(index);
            self.gallery = gallery::Gallery::default();
            self.close_empty_browser();
            if self.roots.is_empty(){ctx.request_discard("last folder root removed");}
            ctx.request_repaint();
        }
        if open.is_some(){self.tree_selected_directory=None;}
        self.persist_if_changed();
        if !self.gallery_active(){self.gallery.suspend_previews();}
        open
    }
    pub fn gallery_enabled(&self)->bool {self.thumbnails}
    fn close_empty_browser(&mut self){
        if self.roots.is_empty(){
            self.set_gallery_enabled(false);
            self.gallery=gallery::Gallery::default();
            self.tree_selected_directory=None;
            self.locate_root=None;
            self.filter.clear();
        }
    }
    fn set_gallery_enabled(&mut self,enabled:bool){
        if self.thumbnails && !enabled {
            self.tree_selected_directory=self.gallery.selected.as_ref().map(|(_,path)|path.clone());
            self.gallery.reveal=self.gallery.selected.clone();
            self.filter.clear();
        }
        self.thumbnails=enabled;self.gallery_active=enabled;self.gallery.invalidate_tree();self.rows_valid=false;if !enabled{self.gallery.suspend_previews();}
    }
    pub fn gallery_active(&self)->bool {self.thumbnails&&self.gallery_active}
    pub fn activate_gallery(&mut self){self.gallery_active=self.thumbnails;}
    pub fn deactivate_gallery(&mut self){self.gallery_active=false;self.gallery.suspend_previews();}
    pub fn show_gallery_page(&mut self,ui:&mut egui::Ui,active:Option<&Path>)->Option<(PathBuf,PathBuf)>{
        let open=self.show_gallery(ui,active);self.persist_if_changed();open
    }
}
