//! User-owned reading configurations, with no bundled sources.
use crate::localization::tr;
use std::path::PathBuf;
mod downloads;
mod engine;
mod library;
mod narration;
mod paragraphs;
mod public_pages;
mod regroup;
mod script;
mod sources;
mod voice;
mod workspace;
mod xpath;
pub use sources::Projects;

pub fn is_project(path: &std::path::Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("uybk"))
        || is_reader(path)
}
pub fn is_reader(path: &std::path::Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("uybk-reader"))
}
pub fn reader_title(path: &std::path::Path) -> String {
    let title=reader_link(path).map(|link|link.title).unwrap_or_else(|_|path.file_stem().unwrap_or_default().to_string_lossy().trim_start_matches("阅读-").to_owned());
    format!("{}-{}",tr("阅读"),title)
}
pub fn reader_fallback_title(path: &std::path::Path) -> String {
    let name=path.file_stem().unwrap_or_default().to_string_lossy();
    format!("{}-{}",tr("阅读"),name.strip_prefix("阅读-").unwrap_or(&name))
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ReaderLink {
    pub project: PathBuf,
    pub book: String,
    pub title: String,
}
pub(super) fn reader_link(path: &std::path::Path) -> Result<ReaderLink, String> {
    let bytes = engine::limited(
        std::fs::File::open(path).map_err(|e| e.to_string())?,
        32 * 1024,
    )?;
    let mut link: ReaderLink = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if link.book.len() != 64
        || !link.book.bytes().all(|c| c.is_ascii_hexdigit())
        || link
            .project
            .extension()
            .is_none_or(|extension| !extension.eq_ignore_ascii_case("uybk"))
    {
        return Err(tr("无效的书籍缓存标识").into());
    }
    link.project = std::fs::canonicalize(&link.project).map_err(|e| e.to_string())?;
    Ok(link)
}
pub(super) fn request_reader(
    ctx: &eframe::egui::Context,
    project: &std::path::Path,
    book: &str,
    title: &str,
) -> Result<(), String> {
    if book.len() != 64 || !book.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(tr("无效的书籍缓存标识").into());
    }
    let project = std::fs::canonicalize(project).map_err(|e| e.to_string())?;
    let name: String = title
        .chars()
        .filter(|c| !c.is_control() && !"<>:\"/\\|?*".contains(*c))
        .take(40)
        .collect();
    let path = library::root(&project).join(book).join(format!(
        "阅读-{}.uybk-reader",
        name.trim().trim_matches('.')
    ));
    let link = ReaderLink {
        project,
        book: book.into(),
        title: title.into(),
    };
    library::write(
        &path,
        &serde_json::to_vec(&link).map_err(|e| e.to_string())?,
    )?;
    ctx.data_mut(|data| {
        data.insert_temp(
            eframe::egui::Id::new("reading_open_reader"),
            (path, format!("{}-{}",tr("阅读"),title)),
        )
    });
    ctx.request_repaint();
    Ok(())
}
pub fn take_reader_request(ctx: &eframe::egui::Context) -> Option<(PathBuf, String)> {
    ctx.data_mut(|data| data.remove_temp(eframe::egui::Id::new("reading_open_reader")))
}
pub(super) fn content_area(ui: &mut eframe::egui::Ui) -> eframe::egui::Ui {
    use eframe::egui;
    let full = ui.available_rect_before_wrap();
    ui.advance_cursor_after_rect(full);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("reading_content")
            .max_rect(full)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(full));
    child
}
pub(super) fn status_badge(ui: &mut eframe::egui::Ui, text: &str, error: bool) {
    use eframe::egui;
    if text.is_empty() {
        return;
    }
    let color = if error {
        ui.visuals().error_fg_color
    } else {
        ui.visuals().weak_text_color()
    };
    let label = if error {
        tr("发生错误")
    } else {
        text.lines().next().unwrap_or_default()
    };
    let width = (ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            egui::TextStyle::Button.resolve(ui.style()),
            color,
        )
        .size()
        .x
        + ui.spacing().button_padding.x * 2.0)
        .min(160.0);
    let response = ui
        .add_sized(
            [width, ui.spacing().interact_size.y],
            egui::Button::new(egui::RichText::new(label).color(color))
                .stroke(egui::Stroke::new(1.0, color))
                .truncate(),
        )
        .on_hover_ui(|ui| {
            ui.set_max_width(560.0);
            ui.add(egui::Label::new(text).wrap().selectable(true));
        });
    let popup = response.id.with("reading_status_details");
    if response.clicked() {
        egui::Popup::toggle_id(ui.ctx(), popup);
    }
    crate::egui_compat::popup_below_widget(
        ui,
        popup,
        &response,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_width(
                560.0_f32
                    .min(ui.ctx().content_rect().width() - 40.0)
                    .max(120.0),
            );
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(text).wrap().selectable(true));
                });
        },
    );
}

pub fn create() -> Option<PathBuf> {
    let mut path = rfd::FileDialog::new()
        .set_file_name("Reading.uybk")
        .add_filter("UYBK", &["uybk"])
        .save_file()?;
    path.set_extension("uybk");
    match sources::create(&path) {
        Ok(()) => Some(path),
        Err(error) => {
            rfd::MessageDialog::new()
                .set_title(tr("创建失败"))
                .set_description(error.to_string())
                .set_level(rfd::MessageLevel::Error)
                .show();
            None
        }
    }
}

#[cfg(test)]
mod reader_link_tests {
    use super::*;
    #[test]
    fn reader_links_are_internal_projects() {
        assert!(is_project(std::path::Path::new("book.uybk-reader")));
        assert!(!is_project(std::path::Path::new("book.uybk-reader.bak")));
    }
    #[test]
    fn reader_link_reopens_same_canonical_project() {
        let directory = std::env::temp_dir().join(format!(
            "reading-link-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let project = directory.join("Reading.uybk");
        sources::create(&project).unwrap();
        let ctx = eframe::egui::Context::default();
        let id = library::id(b"text");
        request_reader(&ctx, &project, &id, "Title").unwrap();
        let (path, title) = take_reader_request(&ctx).unwrap();
        assert_eq!(title, format!("{}-Title",tr("阅读")));
        let link = reader_link(&path).unwrap();
        assert_eq!(link.project, std::fs::canonicalize(&project).unwrap());
        assert_eq!(link.book, id);
        let book_directory = path.parent().unwrap().to_owned();
        let cache_directory = book_directory.parent().unwrap().to_owned();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(book_directory).unwrap();
        std::fs::remove_dir(cache_directory).unwrap();
        std::fs::remove_file(project).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}
