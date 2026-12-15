//! Reader controls and the mapping between synthesized audio and source text.
use super::{
    library::Settings,
    paragraphs::Paragraph,
    voice::{Event, Player, Utterance, Waiting},
};
use crate::{localization::tr, speech_component::Engine};
use eframe::egui;
use serde::{Deserialize, Serialize, de::IntoDeserializer};
use std::{ops::Range, time::Instant};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Options {
    #[serde(deserialize_with = "deserialize_engine")]
    pub(super) engine: Engine,
    // Retain the original Kokoro sid key in existing project settings.
    sid: u32,
    qwen_sid: u32,
    qwen_style: u32,
    pub(super) speed: f32,
}

fn deserialize_engine<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Engine, D::Error> {
    let name = String::deserialize(de)?;
    // Older library.json files can name a retired engine. Keep the rest of the library intact.
    if name == "gsv" {
        return Ok(if Engine::Qwen3.ready() {
            Engine::Qwen3
        } else {
            Engine::Kokoro
        });
    }
    Engine::deserialize(name.into_deserializer())
}

impl Default for Options {
    fn default() -> Self {
        Self {
            engine: Engine::Kokoro,
            sid: 3,
            qwen_sid: 0,
            qwen_style: 1,
            speed: 1.0,
        }
    }
}

// In the same order as SPEAKERS and STYLES in qwen_tts/worker.py.
const QWEN_VOICES: [&str; 9] = [
    "苏瑶",
    "福伯",
    "十三",
    "晓东",
    "程川",
    "甜茶",
    "艾登",
    "小野杏",
    "素熙",
];
const QWEN_STYLES: [&str; 5] = ["自然", "小说演绎", "温柔", "沉稳", "悬疑"];

impl Options {
    pub(super) fn speaker(self) -> u32 {
        match self.engine {
            Engine::Kokoro => self.sid,
            Engine::Qwen3 => self.qwen_sid,
        }
    }

    pub(super) fn style(self) -> u32 {
        if self.engine == Engine::Qwen3 {
            self.qwen_style
        } else {
            0
        }
    }

    fn preview_text(self) -> &'static str {
        match self.engine {
            Engine::Kokoro => "晨光落在窗前，远处传来清脆的鸟鸣。新的一天开始了。",
            Engine::Qwen3 => "雨停了。她推开门，惊讶地问：“你怎么还在这里？”",
        }
    }

    pub(super) fn normalize(&mut self) {
        if !(3..=102).contains(&self.sid) {
            self.sid = Self::default().sid;
        }
        if self.qwen_sid as usize >= QWEN_VOICES.len() {
            self.qwen_sid = Self::default().qwen_sid;
        }
        if self.qwen_style as usize >= QWEN_STYLES.len() {
            self.qwen_style = Self::default().qwen_style;
        }
        if !(0.75..=2.0).contains(&self.speed) {
            self.speed = 1.0;
        }
    }
}

// Mandarin voices in kokoro-multi-lang-v1_1, numbered within each group.
fn voice_name(sid: u32) -> String {
    let (label, number) = if sid < 58 {
        (tr("女声"), sid - 2)
    } else {
        (tr("男声"), sid - 57)
    };
    format!("{label} {number:02}")
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Sentence {
    pub paragraph: usize,
    pub bytes: Range<usize>,
}

// Keep short interjections with the rest of the same reply. An isolated
// one-word exclamation gives the synthesizer almost no speaker context.
fn starts_short_reply(before: &str, after: &str) -> bool {
    let mut tail = before.chars().rev().take(4);
    let Some(quote) = tail.find(|c| matches!(c, '“' | '‘' | '「' | '『' | '"')) else {
        return false;
    };
    let closing = match quote {
        '“' => '”',
        '‘' => '’',
        '「' => '」',
        '『' => '』',
        _ => '"',
    };
    let mut more_words = false;
    for c in after.chars().take(16) {
        if c == closing {
            return more_words;
        }
        if c == quote {
            return false;
        }
        more_words |= c.is_alphanumeric();
    }
    false
}

fn sentences(paragraphs: &[Paragraph], start: usize, join_replies: bool) -> Vec<Sentence> {
    let mut result = Vec::new();
    for (paragraph, line) in paragraphs.iter().enumerate().skip(start) {
        let text = &line.text;
        let mut begin = 0;
        let mut count = 0;
        let mut chars = text.char_indices().peekable();
        while let Some((pos, ch)) = chars.next() {
            count += 1;
            let end = matches!(ch, '。' | '？' | '！' | '；' | '?' | '!' | ';' | '…')
                || (ch == '.' && chars.peek().is_none_or(|(_, next)| next.is_whitespace()))
                || (count >= 70 && matches!(ch, '，' | ',' | '、' | ' ' | '：'))
                || count >= 120;
            if !end && chars.peek().is_some() {
                continue;
            }
            let mut after = pos + ch.len_utf8();
            if join_replies
                && count < 104
                && matches!(ch, '。' | '？' | '！' | '?' | '!')
                && starts_short_reply(&text[begin..pos], &text[after..])
            {
                continue;
            }
            while let Some(&(i, c)) = chars.peek() {
                if !matches!(
                    c,
                    '”' | '’'
                        | '」'
                        | '』'
                        | '》'
                        | '）'
                        | '"'
                        | '!'
                        | '?'
                        | '！'
                        | '？'
                        | '…'
                        | '。'
                ) {
                    break;
                }
                after = i + c.len_utf8();
                chars.next();
            }
            let raw = &text[begin..after];
            let trimmed = raw.trim();
            if trimmed.chars().any(char::is_alphanumeric) {
                let first = after - raw.trim_start().len();
                result.push(Sentence {
                    paragraph,
                    bytes: first..first + trimmed.len(),
                });
            }
            begin = after;
            count = 0;
        }
    }
    result
}

struct Session {
    spans: Vec<Sentence>,
    index: usize,
    player: Option<Player>,
    paused: bool,
    audible: bool,
    follow: bool,
}

impl Session {
    fn play(&mut self, ctx: &egui::Context, paragraphs: &[Paragraph], options: Options) {
        self.paused = false;
        self.follow = true;
        if let Some(player) = &self.player {
            player.set_paused(false);
            return;
        }
        self.spans.drain(..self.index);
        self.index = 0;
        self.audible = false;
        let input = self
            .spans
            .iter()
            .map(|span| Utterance {
                paragraph: span.paragraph,
                text: paragraphs[span.paragraph].text[span.bytes.clone()].to_owned(),
            })
            .collect();
        self.player = Some(Player::start(input, options, ctx.clone()));
    }
}

#[derive(Default)]
pub(super) struct Narrator {
    session: Option<Session>,
    sample: Option<Player>,
    // A preview always releases the chapter player, so only one can be waiting.
    waiting: Option<(Waiting, Instant)>,
    settings_open: bool,
    pub error: String,
}

impl Narrator {
    pub(super) fn start(
        &mut self,
        ctx: &egui::Context,
        paragraphs: &[Paragraph],
        start: usize,
        settings: &mut Settings,
    ) {
        if self.sample.take().is_some() {
            self.waiting = None;
        } else if let Some((_, since)) = &mut self.waiting {
            // Don't count time spent paused as time waiting for speech.
            *since = Instant::now();
        }
        self.error.clear();
        if self.session.is_none() {
            let options = settings.narration;
            let join_replies = options.engine == Engine::Qwen3 && options.style() <= 1;
            let spans = sentences(paragraphs, start, join_replies);
            if spans.is_empty() {
                self.error = tr("当前章节没有可朗读的内容。").into();
                return;
            }
            self.session = Some(Session {
                spans,
                index: 0,
                player: None,
                paused: false,
                audible: false,
                follow: true,
            });
        }
        settings.auto_scroll = false;
        self.session
            .as_mut()
            .unwrap()
            .play(ctx, paragraphs, settings.narration);
    }

    pub(super) fn pause(&mut self, release: bool) {
        if self.sample.take().is_some() || release {
            self.waiting = None;
        }
        if let Some(session) = self.session.as_mut() {
            session.paused = true;
            if release {
                session.player = None;
            } else if let Some(player) = &session.player {
                player.set_paused(true);
            }
        }
    }

    pub(super) fn on_tab_hidden(&mut self) {
        self.settings_open = false;
        self.pause(true);
    }

    pub(super) fn active(&self) -> bool {
        self.session.as_ref().is_some_and(|session| !session.paused)
    }

    pub(super) fn highlight(&mut self) -> Option<(&Sentence, bool)> {
        let s = self.session.as_mut()?;
        if !s.audible || s.paused || self.waiting.is_some() {
            return None;
        }
        Some((s.spans.get(s.index)?, std::mem::take(&mut s.follow)))
    }

    fn current_player(&self) -> Option<&Player> {
        self.sample.as_ref().or_else(|| {
            self.session
                .as_ref()
                .filter(|s| !s.paused)
                .and_then(|s| s.player.as_ref())
        })
    }

    // Only the end of real chapter audio can advance the reader. Auditions
    // and cancellation deliberately do not share this completion signal.
    pub(super) fn poll(&mut self) -> bool {
        while let Some(event) = self.current_player().and_then(Player::poll) {
            match event {
                Event::Waiting(stage) => {
                    if self.waiting.is_none_or(|(last, _)| last != stage) {
                        self.waiting = Some((stage, Instant::now()));
                    }
                }
                Event::Playing(index) => {
                    self.waiting = None;
                    if let Some(session) = self.session.as_mut().filter(|s| !s.paused) {
                        // Resuming the same sentence after buffering must not scroll again.
                        session.follow |= !session.audible || session.index != index;
                        session.index = index;
                        session.audible = true;
                    }
                }
                Event::Finished | Event::Error(_) => {
                    self.waiting = None;
                    let preview = self.sample.take().is_some();
                    if !preview {
                        self.session = None;
                    }
                    if let Event::Error(error) = event {
                        self.error = error;
                        return false;
                    }
                    return !preview;
                }
            }
        }
        false
    }

    fn show_wait(&self, ui: &mut egui::Ui, engine: Engine) {
        if self.current_player().is_none() {
            return;
        }
        let Some((stage, since)) = self.waiting.filter(|_| engine == Engine::Qwen3) else {
            if engine == Engine::Kokoro
                && self
                    .session
                    .as_ref()
                    .is_some_and(|s| !s.paused && !s.audible)
            {
                ui.spinner().on_hover_text(tr("正在准备朗读…"));
            }
            return;
        };
        let label = tr(match stage {
            Waiting::Loading => "加载模型 {n} 秒",
            Waiting::Synthesizing => "合成语音 {n} 秒",
            Waiting::Buffering => "缓冲语音 {n} 秒",
        })
        .replace("{n}", &since.elapsed().as_secs().to_string());
        // Keep the previous-chapter button on this row even in a narrow reader.
        let color = ui.visuals().text_color();
        let previous = ui.painter().layout_no_wrap(
            tr("上一章").into(),
            egui::TextStyle::Button.resolve(ui.style()),
            color,
        );
        let room = ui.available_size_before_wrap().x
            - previous.size().x
            - 2.0 * ui.spacing().button_padding.x
            - 2.0 * ui.spacing().item_spacing.x;
        const SPINNER: f32 = 14.0;
        if room < SPINNER {
            return;
        }
        ui.add(egui::Spinner::new().size(SPINNER))
            .on_hover_text(&label);
        let text =
            ui.painter()
                .layout_no_wrap(label, egui::TextStyle::Small.resolve(ui.style()), color);
        if room >= SPINNER + text.size().x {
            ui.label(text);
        }
    }

    pub(super) fn controls(
        &mut self,
        ui: &mut egui::Ui,
        paragraphs: &[Paragraph],
        start: usize,
        settings: &mut Settings,
        busy: bool,
    ) -> bool {
        let before = (settings.auto_scroll, settings.narration);
        let label = if self.active() {
            "暂停朗读"
        } else if self.session.is_some() {
            "继续朗读"
        } else {
            "朗读"
        };
        let button = ui.add_enabled(!busy || self.active(), egui::Button::new(tr(label)));
        let pressed = button
            .on_hover_text(tr("朗读时按句高亮，自动滚动将暂停。"))
            .clicked();
        let gear = ui.add_sized(
            [ui.spacing().interact_size.y; 2],
            egui::Button::new("").frame(false),
        );
        crate::icons::paint(
            ui,
            crate::icons::Icon::Gear,
            gear.rect.shrink(2.0),
            ui.visuals().text_color(),
        );
        let gear = gear.on_hover_text(tr("朗读设置"));
        if gear.clicked() {
            self.settings_open = !self.settings_open;
        }
        if pressed {
            if self.active() {
                self.pause(false);
            } else if settings.narration.engine.ready() {
                self.start(ui.ctx(), paragraphs, start, settings);
            } else {
                self.settings_open = true;
            }
        }
        if self.session.is_some() && ui.button(tr("停止朗读")).clicked() {
            self.session = None;
            if self.sample.is_none() {
                self.waiting = None;
            }
        }
        if self.settings_open {
            let preview = settings_popup(
                &gear,
                &mut self.settings_open,
                &mut settings.narration,
                self.sample.is_some(),
                Engine::ready,
            );
            let options = settings.narration;
            if before.1 != options {
                self.error.clear();
                let restart = self.active() && options.engine.ready();
                self.pause(true);
                if restart {
                    self.start(ui.ctx(), paragraphs, start, settings);
                }
            }
            if preview {
                self.waiting = None;
                if self.sample.take().is_none() {
                    self.pause(true);
                    self.error.clear();
                    self.sample = Some(Player::start(
                        vec![Utterance {
                            paragraph: 0,
                            text: options.preview_text().into(),
                        }],
                        options,
                        ui.ctx().clone(),
                    ));
                }
            }
        }
        self.show_wait(ui, settings.narration.engine);
        before != (settings.auto_scroll, settings.narration)
    }
}

fn picker(
    ui: &mut egui::Ui,
    id: &'static str,
    selected: &mut u32,
    values: std::ops::RangeInclusive<u32>,
    label: impl Fn(u32) -> String,
) -> bool {
    egui::ComboBox::from_id_salt(id)
        .selected_text(label(*selected))
        .width(145.0)
        .show_ui(ui, |ui| {
            for value in values {
                ui.selectable_value(selected, value, label(value));
            }
            let ctx = ui.ctx();
            ctx.input(|i| i.pointer.any_click())
                && ctx
                    .pointer_interact_pos()
                    .and_then(|pos| ctx.layer_id_at(pos))
                    == Some(ui.layer_id())
        })
        .inner
        .unwrap_or(false)
}

fn settings_popup(
    gear: &egui::Response,
    open: &mut bool,
    options: &mut Options,
    previewing: bool,
    installed: impl Fn(Engine) -> bool,
) -> bool {
    let mut preview = false;
    let mut clicked_in_list = false;
    // ComboBox uses egui's single memory-managed popup slot. Keep the parent
    // independent, including clicks on the list's separate foreground layer.
    egui::Popup::from_response(gear)
        .id(gear.id.with("kokoro_settings"))
        .open_bool(open)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(275.0);
            ui.strong(tr("朗读设置"));
            ui.horizontal(|ui| {
                ui.label(tr("引擎"));
                let mut engine = options.engine.label().to_owned();
                let choices = [Engine::Kokoro, Engine::Qwen3];
                if crate::theme::small_selector(
                    ui,
                    &mut engine,
                    choices.map(|e| (e.label(), e.label())),
                ) {
                    if let Some(selected) = choices.into_iter().find(|e| e.label() == engine) {
                        options.engine = selected;
                    }
                }
            });
            if !installed(options.engine) {
                ui.label(tr(match options.engine {
                    Engine::Kokoro => "请先在第三方支持中安装 Kokoro 朗读组件。",
                    Engine::Qwen3 => "请先在第三方支持中安装 Qwen3-TTS 朗读组件。",
                }));
                if ui.button(tr("管理第三方组件…")).clicked() {
                    crate::third_party::request_open(ui.ctx());
                    ui.close();
                }
                return;
            }
            ui.horizontal(|ui| {
                ui.label(tr("音色"));
                clicked_in_list |= if options.engine == Engine::Qwen3 {
                    picker(ui, "qwen_speaker", &mut options.qwen_sid, 0..=8, |i| {
                        tr(QWEN_VOICES[i as usize]).to_owned()
                    })
                } else {
                    picker(ui, "kokoro_speaker", &mut options.sid, 3..=102, voice_name)
                };
                let label = if previewing { "停止试听" } else { "试听" };
                preview = ui.button(tr(label)).clicked();
            });
            if options.engine == Engine::Qwen3 {
                ui.horizontal(|ui| {
                    ui.label(tr("风格"));
                    clicked_in_list |=
                        picker(ui, "qwen_style", &mut options.qwen_style, 0..=4, |i| {
                            tr(QWEN_STYLES[i as usize]).to_owned()
                        });
                });
                if let Ok(device) = crate::qwen_tts::device() {
                    ui.small(device.label());
                }
            }
            ui.horizontal(|ui| {
                ui.label(tr("语速"));
                let mut speed = options.speed.to_string();
                if crate::theme::small_selector(
                    ui,
                    &mut speed,
                    [
                        ("0.75", "0.75×"),
                        ("1", "1×"),
                        ("1.25", "1.25×"),
                        ("1.5", "1.5×"),
                        ("2", "2×"),
                    ],
                ) {
                    options.speed = speed.parse().unwrap_or(options.speed);
                }
            });
        });
    *open |= clicked_in_list;
    preview
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reading::paragraphs;

    #[test]
    fn voice_dropdown_keeps_settings_open_until_outside_click() {
        let ctx = egui::Context::default();
        let mut options = Options::default();
        let mut open = true;
        let mut frame = |events| {
            let mut preview = false;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let gear = ui.button("gear");
                preview |= settings_popup(&gear, &mut open, &mut options, false, |_| true);
            });
            output.textures_delta.clear();
            let centers = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(t) => {
                        Some((t.galley.text().to_owned(), t.pos + 0.5 * t.galley.size()))
                    }
                    _ => None,
                })
                .collect::<std::collections::HashMap<_, _>>();
            (centers, options, open, preview)
        };
        frame(vec![]);
        let (initial, ..) = frame(vec![]);
        let dropdown = initial[&voice_name(3)];
        let sample = initial[tr("试听")];
        assert!(sample.x > dropdown.x && (sample.y - dropdown.y).abs() < 2.0);
        let mut click = |pos| {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            frame(vec![egui::Event::PointerMoved(pos), button(true)]);
            let (_, _, _, preview) = frame(vec![button(false)]);
            frame(vec![]);
            let (labels, options, open, _) = frame(vec![]);
            (labels, options, open, preview)
        };
        let (list, _, open, _) = click(dropdown);
        assert!(open);
        let (after, options, open, _) = click(list[&voice_name(4)]);
        assert!(open && options.sid == 4 && !after.contains_key(&voice_name(3)));
        let (_, options, open, _) = click(after["1.25×"]);
        assert!(open && options.speed == 1.25);
        let (_, _, open, preview) = click(sample);
        assert!(open && preview);
        let (qwen, options, open, _) = click(initial[Engine::Qwen3.label()]);
        assert!(open && options.engine == Engine::Qwen3 && options.style() == 1);
        let (list, ..) = click(qwen[tr("苏瑶")]);
        let (after, options, open, _) = click(list[tr("福伯")]);
        assert!(open && options.speaker() == 1);
        let (list, ..) = click(after[tr("小说演绎")]);
        let (after, options, open, _) = click(list[tr("悬疑")]);
        assert!(open && options.style() == 4);
        let (_, _, open, preview) = click(after[tr("试听")]);
        assert!(open && preview);
        let (after, options, open, _) = click(after["2×"]);
        assert!(open && options.speed == 2.0);
        let (_, options, open, _) = click(after["Kokoro"]);
        assert!(open && options.engine == Engine::Kokoro && options.speaker() == 4);
        let (_, _, open, _) = click(egui::pos2(700.0, 500.0));
        assert!(!open);
    }

    #[test]
    fn retired_engine_migrates_without_losing_reading_or_voice_preferences() {
        let mut old = serde_json::to_value(Settings::default()).unwrap();
        old["narration"] = serde_json::json!({
            "engine": "gsv", "sid": 58, "qwen_sid": 2, "qwen_style": 0, "speed": 1.5
        });
        old["gsv_reference"] = serde_json::json!({"path": "reference.wav", "prompt": "旧文本"});
        old["font"] = 24.0.into();
        old["last_source"] = "上次书源".into();
        let settings: Settings = serde_json::from_value(old).unwrap();
        let options = settings.narration;
        let expected = if Engine::Qwen3.ready() {
            Engine::Qwen3
        } else {
            Engine::Kokoro
        };
        assert_eq!(options.engine, expected);
        assert_eq!(
            (options.sid, options.qwen_sid, options.qwen_style),
            (58, 2, 0)
        );
        assert_eq!(options.speed, 1.5);
        assert_eq!(settings.font, 24.0);
        assert_eq!(settings.last_source, "上次书源");
        let saved = serde_json::to_value(settings).unwrap();
        assert!(saved.get("gsv_reference").is_none());
        assert_ne!(saved["narration"]["engine"], "gsv");
    }

    #[test]
    fn segmentation_preserves_quotes_decimals_and_utf8_offsets() {
        let lines = paragraphs::parse("略过。\n“是真的吗？！”  他说：3.14。再见……\n——\n尾句");
        let spans = sentences(&lines, 1, true);
        let pieces: Vec<_> = spans
            .iter()
            .map(|s| &lines[s.paragraph].text[s.bytes.clone()])
            .collect();
        assert_eq!(pieces, ["“是真的吗？！”", "他说：3.14。", "再见……", "尾句"]);
        let long = "没有句号".repeat(75);
        let splits = sentences(&paragraphs::parse(&long), 0, true);
        assert_eq!(splits.len(), 3);
        assert_eq!(splits[2].bytes.end, long.len());
    }

    #[test]
    fn short_reply_uses_one_voice_context_and_one_exact_highlight() {
        let lines = paragraphs::parse(
            "他问：“走！还等什么？”她笑了。\n「好！」\n她说：“等我回来再去！先歇一歇。”",
        );
        let spans = sentences(&lines, 0, true);
        let pieces: Vec<_> = spans
            .iter()
            .map(|span| &lines[span.paragraph].text[span.bytes.clone()])
            .collect();
        assert_eq!(
            pieces,
            [
                "他问：“走！还等什么？”",
                "她笑了。",
                "「好！」",
                "她说：“等我回来再去！",
                "先歇一歇。”"
            ]
        );
        assert_eq!(sentences(&lines, 0, false).len(), pieces.len() + 1);
    }

    #[test]
    fn only_audio_playback_marks_sentences_and_advances_chapters() {
        let lines = paragraphs::parse("句一。句二！");
        let (player, events, controls) = Player::simulated();
        let mut voice = Narrator {
            session: Some(Session {
                spans: sentences(&lines, 0, false),
                index: 0,
                player: Some(player),
                paused: false,
                audible: false,
                follow: true,
            }),
            ..Default::default()
        };
        assert!(voice.highlight().is_none());
        events.send(Event::Playing(1)).unwrap();
        assert!(!voice.poll());
        let (active, follow) = voice.highlight().unwrap();
        assert_eq!(&lines[0].text[active.bytes.clone()], "句二！");
        assert!(follow);
        assert!(!voice.highlight().unwrap().1);
        voice.pause(false);
        assert!(controls.try_recv().unwrap());
        assert!(!voice.active() && voice.highlight().is_none());
        let mut settings = Settings {
            auto_scroll: true,
            ..Default::default()
        };
        voice.start(&egui::Context::default(), &lines, 0, &mut settings);
        assert!(!controls.try_recv().unwrap());
        assert!(voice.active() && !settings.auto_scroll);
        events.send(Event::Finished).unwrap();
        assert!(voice.poll());
        assert!(!voice.active() && !voice.poll());
        let (sample, events, _) = Player::simulated();
        voice.sample = Some(sample);
        events.send(Event::Finished).unwrap();
        assert!(!voice.poll());
    }

    #[test]
    fn qwen_preview_status_uses_remaining_toolbar_width() {
        let ctx = egui::Context::default();
        let (preview, events, _) = Player::simulated();
        let mut voice = Narrator {
            sample: Some(preview),
            ..Default::default()
        };
        events.send(Event::Waiting(Waiting::Synthesizing)).unwrap();
        assert!(!voice.poll());
        for (width, visible) in [(640.0, true), (60.0, false)] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.set_width(width);
                ui.horizontal_wrapped(|ui| {
                    let top = ui.cursor().top();
                    voice.show_wait(ui, Engine::Qwen3);
                    assert_eq!(ui.cursor().top(), top);
                });
            });
            output.textures_delta.clear();
            let prefix = tr("合成语音 {n} 秒").split("{n}").next().unwrap();
            let shown = output.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Text(t) if t.galley.text().starts_with(prefix))
            });
            assert_eq!(shown, visible);
        }
    }

    #[test]
    fn qwen_waiting_tracks_audio_without_repeating_scroll_or_advancing_on_preview() {
        let lines = paragraphs::parse("句一。句二！");
        let (player, events, _) = Player::simulated();
        let mut voice = Narrator {
            session: Some(Session {
                spans: sentences(&lines, 0, false),
                index: 0,
                player: Some(player),
                paused: false,
                audible: false,
                follow: true,
            }),
            ..Default::default()
        };
        for stage in [Waiting::Loading, Waiting::Synthesizing] {
            events.send(Event::Waiting(stage)).unwrap();
            assert!(!voice.poll());
            assert_eq!(voice.waiting.unwrap().0, stage);
            assert!(voice.highlight().is_none());
        }
        events.send(Event::Playing(0)).unwrap();
        assert!(!voice.poll() && voice.waiting.is_none());
        assert!(voice.highlight().unwrap().1);
        events.send(Event::Waiting(Waiting::Buffering)).unwrap();
        assert!(!voice.poll() && voice.highlight().is_none());
        events.send(Event::Playing(0)).unwrap();
        assert!(!voice.poll() && !voice.highlight().unwrap().1);
        events.send(Event::Playing(1)).unwrap();
        assert!(!voice.poll() && voice.highlight().unwrap().1);
        events.send(Event::Waiting(Waiting::Buffering)).unwrap();
        assert!(!voice.poll());
        voice.pause(false);
        assert!(voice.current_player().is_none());
        voice.on_tab_hidden();
        assert!(voice.waiting.is_none());

        let (preview, events, _) = Player::simulated();
        voice.sample = Some(preview);
        events.send(Event::Waiting(Waiting::Loading)).unwrap();
        assert!(!voice.poll() && voice.waiting.is_some());
        events.send(Event::Playing(0)).unwrap();
        assert!(!voice.poll() && voice.waiting.is_none());
        assert_eq!(voice.session.as_ref().unwrap().index, 1);
        events.send(Event::Waiting(Waiting::Buffering)).unwrap();
        events.send(Event::Error("test".into())).unwrap();
        assert!(!voice.poll() && voice.waiting.is_none());
        assert_eq!(voice.error, "test");
        assert!(voice.sample.is_none() && voice.session.is_some());
    }

    #[test]
    fn qwen_and_kokoro_keep_separate_voice_selections() {
        let mut options: Options = serde_json::from_str(r#"{"sid":58,"speed":1.5}"#).unwrap();
        assert_eq!(options.engine, Engine::Kokoro);
        assert_eq!(options.speaker(), 58);
        options.engine = Engine::Qwen3;
        options.qwen_sid = 8;
        options.qwen_style = 4;
        let mut saved: Options =
            serde_json::from_str(&serde_json::to_string(&options).unwrap()).unwrap();
        saved.normalize();
        assert_eq!((saved.speaker(), saved.style(), saved.speed), (8, 4, 1.5));
        saved.engine = Engine::Kokoro;
        assert_eq!(saved.speaker(), 58);
        saved.engine = Engine::Qwen3;
        saved.qwen_sid = 9;
        saved.qwen_style = 5;
        saved.normalize();
        assert_eq!((saved.speaker(), saved.style()), (0, 1));
    }

    #[test]
    fn voice_options_round_trip_and_old_settings_default_to_mandarin() {
        let mut settings: Options = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.sid, 3);
        settings.sid = 58;
        settings.speed = 1.25;
        let mut restored: Options =
            serde_json::from_value(serde_json::to_value(settings).unwrap()).unwrap();
        assert!(restored == settings);
        restored.speed = -1.0;
        restored.sid = 103;
        restored.normalize();
        assert!(restored == Options::default());
    }
}
