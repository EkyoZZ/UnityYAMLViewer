//! Persistent main-window size and folder width. Window positions are never stored.
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    time::{Duration, Instant},
};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub window_size: Option<[f32; 2]>,
    pub maximized: bool,
    pub folder_width: Option<f32>,
}
impl Settings {
    fn sanitize(&mut self) {
        self.window_size = self.window_size.filter(|size| {
            size.iter()
                .all(|value| value.is_finite() && *value >= 280.0 && *value <= 32768.0)
        });
        self.folder_width = self
            .folder_width
            .filter(|width| width.is_finite() && *width >= 48.0 && *width <= 32768.0);
    }
    fn observe(&mut self, info: &egui::ViewportInfo) {
        if info.minimized == Some(true) || info.fullscreen == Some(true) {
            return;
        }
        if let Some(maximized) = info.maximized {
            self.maximized = maximized;
        }
        if info.maximized != Some(true) {
            if let Some(rect) = info.inner_rect {
                let size = [rect.width().round(), rect.height().round()];
                if size
                    .iter()
                    .all(|value| value.is_finite() && *value >= 280.0 && *value <= 32768.0)
                {
                    self.window_size = Some(size);
                }
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    pub settings: Settings,
    saved: Settings,
    pending: Option<(Settings, Instant)>,
    last_error: Option<String>,
}
impl State {
    pub fn load() -> Self {
        let mut settings = config_path()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            .unwrap_or_default();
        settings.sanitize();
        Self {
            saved: settings.clone(),
            settings,
            ..Default::default()
        }
    }
    pub fn viewport(&self, mut builder: egui::ViewportBuilder) -> egui::ViewportBuilder {
        if let Some([width, height]) = self.settings.window_size {
            builder = builder.with_inner_size([width, height]);
        }
        builder.with_maximized(self.settings.maximized)
    }
    pub fn observe_window(&mut self, ctx: &egui::Context) {
        if ctx.viewport_id() == egui::ViewportId::ROOT {
            ctx.input(|input| self.settings.observe(input.viewport()));
        }
    }
    pub fn save_when_settled(&mut self, ctx: &egui::Context) {
        if self.settings == self.saved {
            self.pending = None;
            return;
        }
        let now = Instant::now();
        if self
            .pending
            .as_ref()
            .is_none_or(|(settings, _)| settings != &self.settings)
        {
            self.pending = Some((self.settings.clone(), now));
        }
        if self.pending.as_ref().is_some_and(|(_, since)| {
            now.saturating_duration_since(*since) >= Duration::from_millis(350)
        }) {
            self.save_now();
        }
        if self.settings != self.saved {
            ctx.request_repaint_after(Duration::from_millis(350));
        }
    }
    pub fn save_now(&mut self) {
        if self.settings == self.saved {
            return;
        }
        let result = (|| -> Result<(), String> {
            let path = config_path().ok_or("Application settings directory unavailable")?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            let temporary = path.with_extension("json.tmp");
            fs::write(
                &temporary,
                serde_json::to_vec_pretty(&self.settings).map_err(|error| error.to_string())?,
            )
            .map_err(|error| error.to_string())?;
            crate::playlist::replace(&temporary, &path)
        })();
        match result {
            Ok(()) => {
                self.saved = self.settings.clone();
                self.pending = None;
                self.last_error = None;
            }
            Err(error) => {
                if self.last_error.as_ref() != Some(&error) {
                    crate::error_log::error("settings/window_layout", &error);
                    self.last_error = Some(error);
                }
                self.pending = Some((
                    self.settings.clone(),
                    Instant::now() + Duration::from_secs(5),
                ));
            }
        }
    }
}
fn config_path() -> Option<std::path::PathBuf> {
    crate::last_open_dir_config_path().map(|path| path.with_file_name("window_layout.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_keeps_size_and_narrow_width_without_persisting_position() {
        let mut settings = Settings {
            window_size: Some([800.0, 630.0]),
            folder_width: Some(48.0),
            maximized: false,
        };
        settings.sanitize();
        let value = serde_json::to_value(&settings).unwrap();
        assert_eq!(value["window_size"], serde_json::json!([800.0, 630.0]));
        assert_eq!(value["folder_width"], 48.0);
        assert_eq!(value.as_object().unwrap().len(), 3);
        let restored: Settings = serde_json::from_value(value).unwrap();
        assert!(restored == settings);
        settings.window_size = Some([0.0, 630.0]);
        settings.folder_width = Some(f32::NAN);
        settings.sanitize();
        assert!(settings.window_size.is_none() && settings.folder_width.is_none());
    }
    #[test]
    fn special_window_states_do_not_replace_normal_size() {
        let mut settings = Settings {
            window_size: Some([800.0, 630.0]),
            ..Default::default()
        };
        let mut info = egui::ViewportInfo {
            inner_rect: Some(egui::Rect::from_min_size(
                egui::pos2(400.0, 300.0),
                egui::vec2(1920.0, 1080.0),
            )),
            maximized: Some(true),
            ..Default::default()
        };
        settings.observe(&info);
        assert!(settings.maximized);
        assert_eq!(settings.window_size, Some([800.0, 630.0]));
        info.maximized = Some(false);
        info.minimized = Some(true);
        settings.observe(&info);
        assert!(settings.maximized);
        info.minimized = Some(false);
        info.fullscreen = Some(true);
        settings.observe(&info);
        assert!(settings.maximized);
        info.fullscreen = Some(false);
        info.inner_rect = Some(egui::Rect::from_min_size(
            egui::pos2(30.0, 40.0),
            egui::vec2(900.0, 700.0),
        ));
        settings.observe(&info);
        assert!(!settings.maximized);
        assert_eq!(settings.window_size, Some([900.0, 700.0]));
    }
}
