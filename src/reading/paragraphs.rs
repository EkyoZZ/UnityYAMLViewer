//! Shared layout for the first-chapter preview and the reader.
use super::{library::Settings, narration::Sentence};
use eframe::egui;
use std::sync::LazyLock;

pub(super) struct Paragraph {
    pub(super) text: String,
    heading: bool,
}

pub(super) fn parse(text: &str) -> Vec<Paragraph> {
    // Some sources group several chapters in a single section. Require a
    // separator before a subtitle so prose like “第一回见到他” stays left aligned.
    static HEADING: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(concat!(
            r"(?i)^(?:第[零〇一二三四五六七八九十百千万两壹贰叁肆伍陆柒捌玖拾佰仟\d]{1,18}[章节節卷部篇回集]",
            r"|chapter\s+\d+|序章|序言|前言|楔子|引子|尾声|尾聲|后记|後記|番外)",
            r"(?:[\s:：、.．]+[^。！？；]{1,48})?$"
        ))
        .unwrap()
    });
    // Keep one entry per nonempty source line, including inline headings:
    // saved reading positions refer to these indices.
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| Paragraph {
            text: line.to_owned(),
            heading: HEADING.is_match(line),
        })
        .collect()
}

fn heading(ui: &mut egui::Ui, title: &str, font: f32, color: egui::Color32) -> egui::Response {
    ui.vertical_centered(|ui| {
        ui.add(egui::Label::new(egui::RichText::new(title).size(font).color(color)).wrap())
    })
    .inner
}

fn highlighted(
    ui: &mut egui::Ui,
    paragraph: &Paragraph,
    sentence: &Sentence,
    follow: bool,
    normal: egui::TextFormat,
    indent: f32,
) -> egui::Response {
    let mut spoken = normal.clone();
    (spoken.color, spoken.background) = if normal.color.intensity() > 0.5 {
        (
            egui::Color32::from_rgb(154, 210, 255),
            egui::Color32::from_rgb(30, 64, 102),
        )
    } else {
        (
            egui::Color32::from_rgb(0, 64, 160),
            egui::Color32::from_rgb(213, 232, 255),
        )
    };
    let text = &paragraph.text;
    let bytes = &sentence.bytes;
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    if paragraph.heading {
        job.halign = egui::Align::Center;
    }
    if bytes.start > 0 {
        job.append(&text[..bytes.start], 0.0, normal.clone());
    }
    job.append(&text[bytes.clone()], 0.0, spoken);
    if bytes.end < text.len() {
        job.append(&text[bytes.end..], 0.0, normal);
    }
    if !paragraph.heading {
        job.sections[0].leading_space = indent;
    }
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let label = egui::Label::new(galley.clone());
    let response = if paragraph.heading {
        ui.vertical_centered(|ui| ui.add(label)).inner
    } else {
        ui.add(label)
    };
    if follow {
        let mut first = egui::text::CCursor::end_of_str(&text[..bytes.start]);
        first.prefer_next_row = true;
        let last = egui::text::CCursor::end_of_str(&text[..bytes.end]);
        let rect = galley
            .pos_from_cursor(first)
            .union(galley.pos_from_cursor(last))
            .translate(response.rect.left_top().to_vec2());
        let clip = ui.clip_rect();
        if rect.top() < clip.top() || rect.bottom() > clip.bottom() {
            ui.scroll_to_rect(
                rect,
                Some(if rect.height() > clip.height() {
                    egui::Align::Min
                } else {
                    egui::Align::Center
                }),
            );
        }
    }
    response
}

#[derive(Default)]
pub(super) struct Heights {
    key: [f32; 5],
    rows: Vec<f32>,
}

pub(super) fn show(
    ui: &mut egui::Ui,
    title: &str,
    paragraphs: &[Paragraph],
    settings: &Settings,
    color: egui::Color32,
    restore: Option<usize>,
    highlight: Option<(&Sentence, bool)>,
) -> Option<usize> {
    show_cached(
        ui,
        title,
        paragraphs,
        settings,
        color,
        restore,
        highlight,
        &mut Heights::default(),
    )
}

// Owned by a single immutable chapter. Measure once and keep normal layout for narration.
pub(super) fn show_cached(
    ui: &mut egui::Ui,
    title: &str,
    paragraphs: &[Paragraph],
    settings: &Settings,
    color: egui::Color32,
    restore: Option<usize>,
    highlight: Option<(&Sentence, bool)>,
    heights: &mut Heights,
) -> Option<usize> {
    let font = settings.font;
    let width = ui.available_width();
    let key = [
        width,
        font,
        settings.spacing,
        ui.ctx().pixels_per_point(),
        ui.spacing().item_spacing.y,
    ];
    if key != heights.key || heights.rows.len() != paragraphs.len() {
        heights.key = key;
        heights.rows = vec![0.0; paragraphs.len()];
    }
    // Leave room for text even at large font sizes in a narrow window.
    let indent = (2.0 * font).min((width - 2.0 * font).max(0.0));
    heading(ui, title, font, color);
    ui.add_space(12.0);
    let mut first_visible = None;
    for (index, paragraph) in paragraphs.iter().enumerate() {
        let y = ui.next_widget_position().y;
        let height = heights.rows[index];
        if height > 0.0
            && restore.is_none()
            && highlight.is_none()
            && (y + height < ui.clip_rect().top() || y > ui.clip_rect().bottom())
        {
            ui.allocate_space(egui::vec2(width, height));
            ui.add_space(settings.spacing);
            continue;
        }
        let response =
            if let Some((sentence, follow)) = highlight.filter(|(s, _)| s.paragraph == index) {
                highlighted(
                    ui,
                    paragraph,
                    sentence,
                    follow || restore.is_some(),
                    egui::TextFormat::simple(egui::FontId::proportional(font), color),
                    indent,
                )
            } else if paragraph.heading {
                heading(ui, &paragraph.text, font, color)
            } else {
                let mut job = egui::text::LayoutJob::simple(
                    paragraph.text.clone(),
                    egui::FontId::proportional(font),
                    color,
                    width,
                );
                job.sections[0].leading_space = indent;
                // add_sized centers the whole label even with left-aligned text.
                ui.add(egui::Label::new(job).wrap().halign(egui::Align::Min))
            };
        if highlight.is_none() {
            heights.rows[index] = response.rect.height();
        }
        if restore == Some(index) && highlight.is_none() {
            response.scroll_to_me(Some(egui::Align::Min));
        }
        if first_visible.is_none() && response.rect.bottom() >= ui.clip_rect().top() {
            first_visible = Some(index);
        }
        ui.add_space(settings.spacing);
    }
    first_visible
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_standalone_chapter_markers_are_headings() {
        let lines = parse(
            "　　少年一头雾水。\r\n\n第3章 日出\n第三章\n第十二回：归来\n\
             第一回见到他\n第三章里提到过。\n“第三章？”\n日出\nChapter 4 Sunrise",
        );
        assert_eq!(lines[0].text, "少年一头雾水。");
        assert_eq!(
            lines.iter().map(|p| p.heading).collect::<Vec<_>>(),
            [false, true, true, true, false, false, false, false, true]
        );
    }

    #[test]
    fn offscreen_rows_keep_scroll_extent_and_position() {
        let ctx = egui::Context::default();
        let lines =
            parse(&"Some long paragraph with words that wrap across several lines.\n".repeat(100));
        let mut heights = Heights::default();
        let mut measure = |width: f32| {
            let mut result = None;
            let mut output = ctx.run_ui(Default::default(), |ui| {
                ui.set_width(width);
                let y = ui.next_widget_position().y;
                ui.set_clip_rect(egui::Rect::from_min_size(
                    egui::pos2(0., y + 500.),
                    egui::vec2(width, 200.),
                ));
                let first = show_cached(
                    ui,
                    "Title",
                    &lines,
                    &Settings::default(),
                    egui::Color32::WHITE,
                    None,
                    None,
                    &mut heights,
                );
                result = Some((first, ui.next_widget_position().y - y));
            });
            output.textures_delta.clear();
            result.unwrap()
        };
        let initial = measure(300.);
        assert!(initial.0.is_some_and(|line| line > 0));
        assert_eq!(measure(300.), initial);
        assert!(measure(150.).1 > initial.1);
    }

    #[test]
    fn highlighted_sentence_keeps_text_indent_and_theme_contrast() {
        for color in [egui::Color32::WHITE, egui::Color32::BLACK] {
            let ctx = egui::Context::default();
            let lines = parse("第一句话。第二句话。");
            let current = Sentence {
                paragraph: 0,
                bytes: 0.."第一句话。".len(),
            };
            let mut output = ctx.run_ui(Default::default(), |ui| {
                ui.style_mut().interaction.selectable_labels = false;
                show(
                    ui,
                    "Title",
                    &lines,
                    &Settings::default(),
                    color,
                    None,
                    Some((&current, true)),
                );
            });
            output.textures_delta.clear();
            let job = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(t) if t.galley.text() == lines[0].text => Some(&t.galley.job),
                    _ => None,
                })
                .unwrap();
            assert_eq!(job.sections.len(), 2);
            assert_eq!(
                job.sections[0].leading_space,
                Settings::default().font * 2.0
            );
            let spoken = &job.sections[0].format;
            assert!(spoken.color.b() > spoken.color.r());
            assert!((spoken.color.intensity() - spoken.background.intensity()).abs() > 0.4);
            assert_eq!(job.sections[1].format.color, color);
        }
    }

    #[test]
    fn only_first_lines_are_indented_and_titles_stay_centered() {
        let ctx = egui::Context::default();
        let settings = Settings::default();
        let long = "A longer line that wraps onto several rows. ".repeat(3);
        let lines = parse(&format!("Hi.\n{long}\n第3章 日出"));
        let mut left = 0.0;
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.set_width(320.0);
            ui.style_mut().interaction.selectable_labels = false;
            left = ui.cursor().left();
            assert_eq!(
                show(
                    ui,
                    "Title",
                    &lines,
                    &settings,
                    egui::Color32::WHITE,
                    None,
                    None
                ),
                Some(0)
            );
        });
        output.textures_delta.clear();
        let text_shape = |text: &str| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(t) if t.galley.text() == text => Some(t),
                    _ => None,
                })
                .unwrap()
        };
        for title in ["Title", "第3章 日出"] {
            let shape = text_shape(title);
            let center = shape.pos.x + shape.galley.rect.center().x;
            assert!((center - left - 160.0).abs() < 1.0);
        }
        for line in &lines[..2] {
            let shape = text_shape(&line.text);
            let first = shape.galley.rows[0].rect_without_leading_space();
            assert!((shape.pos.x + first.left() - left - 2.0 * settings.font).abs() < 1.0);
        }
        let wrapped = text_shape(&lines[1].text);
        assert!(wrapped.galley.rows.len() > 1);
        for row in &wrapped.galley.rows[1..] {
            assert!((wrapped.pos.x + row.rect_without_leading_space().left() - left).abs() < 1.0);
        }
    }
}
