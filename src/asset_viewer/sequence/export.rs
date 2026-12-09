use super::Mode;
use crate::{asset_viewer::graphic_editor::editor_confirmation, localization::tr};
use eframe::egui;
use std::{path::PathBuf, sync::mpsc};

type WriteJob = Box<dyn FnOnce() -> Result<String, String> + Send>;

#[derive(Default)]
pub(super) enum State {
    #[default]
    Idle,
    Overwrite {
        path: PathBuf,
        mode: Mode,
        write: WriteJob,
    },
    Running {
        mode: Mode,
        result: mpsc::Receiver<Result<String, String>>,
    },
    Complete {
        mode: Mode,
        message: String,
    },
}

impl State {
    pub(super) fn running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    pub(super) fn has_dialog(&self) -> bool {
        matches!(self, Self::Overwrite { .. } | Self::Complete { .. })
    }

    pub(super) fn queue(
        &mut self,
        ctx: &egui::Context,
        mode: Mode,
        overwrite: Option<PathBuf>,
        write: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        if let Some(path) = overwrite {
            *self = Self::Overwrite {
                path,
                mode,
                write: Box::new(write),
            };
        } else {
            self.start(ctx, mode, write);
        }
    }

    fn start(
        &mut self,
        ctx: &egui::Context,
        mode: Mode,
        write: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        let (sender, result) = mpsc::channel();
        *self = Self::Running { mode, result };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(write());
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        });
    }

    pub(super) fn poll(&mut self, status: &mut String) {
        let Self::Running { mode, result } = self else {
            return;
        };
        let result = match result.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(tr("图片处理任务中断，请重试。").into()),
        };
        match result {
            Ok(message) => {
                status.clone_from(&message);
                *self = Self::Complete {
                    mode: *mode,
                    message,
                };
            }
            Err(error) => {
                *status = error;
                *self = Self::Idle;
            }
        }
    }

    pub(super) fn show_dialog(&mut self, ui: &egui::Ui, id: egui::Id) {
        if let Self::Overwrite { path, .. } = self {
            let choice = editor_confirmation(
                ui,
                egui::Modal::new(id.with("overwrite_tpsheet")),
                tr("同时导出 tpsheet"),
                tr("已有同名 tpsheet，是否覆盖？"),
                tr("取消"),
                tr("覆盖"),
                |ui| {
                    ui.add(
                        egui::Label::new(path.display().to_string())
                            .wrap()
                            .selectable(true),
                    );
                },
            );
            if let Some(overwrite) = choice
                && let Self::Overwrite { mode, write, .. } = std::mem::take(self)
                && overwrite
            {
                self.start(ui.ctx(), mode, write);
            }
        } else {
            self.show_completion(ui.ctx(), id);
        }
    }

    pub(super) fn show_completion(&mut self, ctx: &egui::Context, id: egui::Id) {
        let Self::Complete { mode, message } = self else {
            return;
        };
        let modal = egui::Modal::new(id.with("export_complete")).show(ctx, |ui| {
            ui.set_width(420.0_f32.min((ctx.content_rect().width() - 32.0).max(1.0)));
            ui.vertical_centered(|ui| {
                ui.heading(tr(if *mode == Mode::Atlas {
                    "图集导出完成"
                } else {
                    "序列导出完成"
                }));
            });
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.5)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(message.as_str()).wrap().selectable(true));
                });
            ui.separator();
            ui.vertical_centered(|ui| {
                ui.add_sized([84., 30.], egui::Button::new(tr("确定")))
                    .clicked()
            })
            .inner
        });
        if modal.inner || modal.should_close() {
            *self = Self::Idle;
        }
    }
}
