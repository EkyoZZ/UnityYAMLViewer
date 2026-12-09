use super::{Editor, Mode};
use crate::{icons, localization::tr};
use eframe::egui;
use image::RgbaImage;
use std::sync::Arc;

pub(super) fn toggle(ui: &mut egui::Ui, count: Option<usize>, open: &mut bool) -> egui::Response {
    let count = count.map_or_else(|| "…".to_owned(), |count| count.to_string());
    let label = format!("{}: {count}", tr("当前数量"));
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.clone(), font, ui.visuals().text_color());
    let padding = ui.spacing().button_padding;
    let icon_size = egui::vec2(12., 12.);
    let size = egui::vec2(
        galley.size().x + icon_size.x + 4.,
        galley.size().y.max(icon_size.y),
    ) + padding * 2.;
    let response = ui.add(egui::Button::new("").min_size(size));
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &label)
    });
    if response.clicked() {
        *open = !*open;
    }
    let color = ui.style().interact(&response).text_color();
    let center = response.rect.center();
    ui.painter().galley_with_override_text_color(
        egui::pos2(
            response.rect.left() + padding.x,
            center.y - galley.size().y / 2.,
        ),
        galley,
        color,
    );
    let icon = if *open {
        icons::Icon::TriangleDown
    } else {
        icons::Icon::TriangleRight
    };
    let icon_center = egui::pos2(
        response.rect.right() - padding.x - icon_size.x / 2.,
        center.y,
    );
    icons::paint(
        ui,
        icon,
        egui::Rect::from_center_size(icon_center, icon_size),
        color,
    );
    response
}

pub(super) fn split(editor: &mut Editor, ui: &mut egui::Ui, original: &Arc<RgbaImage>) {
    let ready = editor.preview_key == editor.current_preview_key(Some(original))
        && editor.preview_pending.is_none();
    let count = if ready && !editor.preview_error.is_empty() {
        Some(0)
    } else if editor.skip_empty {
        ready.then_some(editor.frame_indices.len())
    } else if editor.meta_active() {
        Some(editor.meta_rects.len())
    } else {
        Some((editor.columns * editor.rows) as usize)
    };
    let open = &mut editor.lists_open[Mode::Split as usize];
    ui.horizontal(|ui| toggle(ui, count, open));
    if !*open {
        return;
    }
    let Some(count) = count else {
        ui.spinner();
        return;
    };
    let Some(naming) = editor.naming.as_ref() else {
        return;
    };
    let row_height = ui
        .spacing()
        .interact_size
        .y
        .max(ui.text_style_height(&egui::TextStyle::Button));
    let mut list = egui::ScrollArea::vertical()
        .id_salt("split_frame_list")
        .max_height(240.);
    if editor.scroll_to_selected {
        let index = if editor.skip_empty {
            editor
                .frame_indices
                .iter()
                .position(|&i| i == editor.selected_cell)
        } else {
            Some(editor.selected_cell)
        };
        if let Some(index) = index {
            let stride = row_height + ui.spacing().item_spacing.y;
            list =
                list.vertical_scroll_offset((index as f32 * stride - 120. + stride / 2.).max(0.));
        }
    }
    list.show_rows(ui, row_height, count, |ui, rows| {
        for row in rows {
            let cell = if editor.skip_empty {
                editor.frame_indices[row]
            } else {
                row
            };
            if ui
                .selectable_label(editor.selected_cell == cell, naming.filename(row as u32))
                .clicked()
            {
                editor.selected_cell = cell;
                editor.playing = false;
                editor.playback_time = None;
            }
        }
    });
    editor.scroll_to_selected = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_button_collapses_and_reopens_on_pointer_click() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut open = true;
        let mut center = egui::Pos2::ZERO;
        let mut draw = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let _ = crate::egui_compat::run_headless(&ctx, input, |ctx| {
                crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        center = toggle(ui, Some(80), &mut open).rect.center();
                    });
                });
            });
            (center, open)
        };
        let (pos, expanded) = draw(Vec::new());
        assert!(expanded);
        let click = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for expected in [false, true] {
            draw(vec![egui::Event::PointerMoved(pos), click(true)]);
            assert_eq!(draw(vec![click(false)]).1, expected);
        }
    }
}
