//! Transitional adapters for context-based panels in headless tests and standalone viewports.
use eframe::egui::{self, Context, InnerResponse, Ui};
pub trait PanelTarget {
    fn with_ui<R>(self, contents: impl FnOnce(&mut Ui) -> R) -> R;
}
impl PanelTarget for &Context {
    fn with_ui<R>(self, contents: impl FnOnce(&mut Ui) -> R) -> R {
        self.root_ui(contents)
    }
}
impl PanelTarget for &mut Ui {
    fn with_ui<R>(self, contents: impl FnOnce(&mut Ui) -> R) -> R {
        contents(self)
    }
}
pub struct CentralPanel(egui::CentralPanel);
impl Default for CentralPanel {
    fn default() -> Self {
        Self(egui::CentralPanel::default())
    }
}
impl CentralPanel {
    pub fn frame(mut self, frame: egui::Frame) -> Self {
        self.0 = self.0.frame(frame);
        self
    }
    pub fn show<R>(
        self,
        target: impl PanelTarget,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        target.with_ui(|ui| self.0.show(ui, contents))
    }
    pub fn show_inside<R>(
        self,
        ui: &mut Ui,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        self.0.show(ui, contents)
    }
}
pub struct Panel(egui::Panel);
impl Panel {
    pub fn left(id: impl egui::AsIdSalt) -> Self {
        Self(egui::Panel::left(id))
    }
    pub fn right(id: impl egui::AsIdSalt) -> Self {
        Self(egui::Panel::right(id))
    }
    pub fn top(id: impl egui::AsIdSalt) -> Self {
        Self(egui::Panel::top(id))
    }
    pub fn bottom(id: impl egui::AsIdSalt) -> Self {
        Self(egui::Panel::bottom(id))
    }
    pub fn frame(mut self, frame: egui::Frame) -> Self {
        self.0 = self.0.frame(frame);
        self
    }
    pub fn resizable(mut self, value: bool) -> Self {
        self.0 = self.0.resizable(value);
        self
    }
    pub fn show_separator_line(mut self, value: bool) -> Self {
        self.0 = self.0.show_separator_line(value);
        self
    }
    pub fn default_width(mut self, value: f32) -> Self {
        self.0 = self.0.default_size(value);
        self
    }
    pub fn min_width(mut self, value: f32) -> Self {
        self.0 = self.0.min_size(value);
        self
    }
    pub fn max_width(mut self, value: f32) -> Self {
        self.0 = self.0.max_size(value);
        self
    }
    pub fn exact_width(mut self, value: f32) -> Self {
        self.0 = self.0.exact_size(value);
        self
    }
    pub fn exact_height(mut self, value: f32) -> Self {
        self.0 = self.0.exact_size(value);
        self
    }
    pub fn default_height(mut self, value: f32) -> Self {
        self.0 = self.0.default_size(value);
        self
    }
    pub fn min_height(mut self, value: f32) -> Self {
        self.0 = self.0.min_size(value);
        self
    }
    pub fn max_height(mut self, value: f32) -> Self {
        self.0 = self.0.max_size(value);
        self
    }
    pub fn width_range(mut self, value: impl Into<egui::emath::Rangef>) -> Self {
        self.0 = self.0.size_range(value);
        self
    }
    pub fn height_range(mut self, value: impl Into<egui::emath::Rangef>) -> Self {
        self.0 = self.0.size_range(value);
        self
    }
    pub fn show<R>(
        self,
        target: impl PanelTarget,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        target.with_ui(|ui| self.0.show(ui, contents))
    }
    pub fn show_inside<R>(
        self,
        ui: &mut Ui,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        self.0.show(ui, contents)
    }
}

pub enum AboveOrBelow {
    Above,
    Below,
}
pub fn popup_below_widget<R>(
    ui: &Ui,
    id: egui::Id,
    response: &egui::Response,
    behavior: egui::PopupCloseBehavior,
    contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    popup_above_or_below_widget(ui, id, response, AboveOrBelow::Below, behavior, contents)
}
pub fn popup_above_or_below_widget<R>(
    _ui: &Ui,
    id: egui::Id,
    response: &egui::Response,
    side: AboveOrBelow,
    behavior: egui::PopupCloseBehavior,
    contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    egui::Popup::from_response(response)
        .id(id)
        .open_memory(None)
        .align(match side {
            AboveOrBelow::Above => egui::emath::RectAlign::TOP_START,
            AboveOrBelow::Below => egui::emath::RectAlign::BOTTOM_START,
        })
        .close_behavior(behavior)
        .show(contents)
        .map(|response| response.inner)
}

pub fn dropped_path(file: &egui::DroppedFileHandle) -> Option<std::path::PathBuf> {
    let path = file.path();
    (!path.as_os_str().is_empty()).then(|| path.to_path_buf())
}

#[cfg(test)]
#[derive(Debug)]
pub struct TestDroppedFile(pub std::path::PathBuf);
#[cfg(test)]
impl egui::DroppedFile for TestDroppedFile {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Apply a one-shot offset through ScrollArea's public builder API.
pub fn request_scroll_offset(ctx: &Context, id: egui::Id, offset: egui::Vec2) {
    ctx.data_mut(|data| {
        data.insert_temp(id.with("requested_scroll_offset"), offset);
    });
}
pub fn take_scroll_offset(ctx: &Context, id: egui::Id) -> Option<egui::Vec2> {
    ctx.data_mut(|data| data.remove_temp(id.with("requested_scroll_offset")))
}

/// Headless UI tests inspect output without a renderer; acknowledge texture deltas on drop.
#[cfg(test)]
pub struct HeadlessOutput(egui::FullOutput);
#[cfg(test)]
impl std::ops::Deref for HeadlessOutput {
    type Target = egui::FullOutput;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[cfg(test)]
impl Drop for HeadlessOutput {
    fn drop(&mut self) {
        self.0.textures_delta.clear();
    }
}
#[cfg(test)]
pub fn run_headless(
    ctx: &Context,
    input: egui::RawInput,
    contents: impl FnMut(&Context),
) -> HeadlessOutput {
    HeadlessOutput(ctx.run_pass(input, contents))
}
