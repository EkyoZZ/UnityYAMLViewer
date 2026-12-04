//! Broadcast committed source replacements to every open model preview, including inactive tabs.
use eframe::egui;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct Changes {
    generation: u64,
    files: HashMap<PathBuf, u64>,
}
fn state(ctx: &egui::Context) -> Arc<Mutex<Changes>> {
    ctx.data_mut(|data| {
        let id = egui::Id::new("animation_source_replacements");
        if let Some(state) = data.get_temp::<Arc<Mutex<Changes>>>(id) {
            return state;
        }
        let state = Arc::new(Mutex::new(Changes::default()));
        data.insert_temp(id, state.clone());
        state
    })
}
pub(crate) fn publish(ctx: &egui::Context, path: &Path) {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let shared = state(ctx);
    let mut changes = shared.lock().unwrap();
    changes.generation = changes.generation.saturating_add(1);
    let generation = changes.generation;
    changes.files.insert(path, generation);
    drop(changes);
    ctx.request_repaint_of(egui::ViewportId::ROOT);
}
pub(crate) fn generation(ctx: &egui::Context) -> u64 {
    state(ctx).lock().unwrap().generation
}
pub(crate) fn changed_since(ctx: &egui::Context, previous: u64) -> (u64, Vec<(PathBuf, u64)>) {
    let shared = state(ctx);
    let changes = shared.lock().unwrap();
    if changes.generation == previous {
        return (previous, Vec::new());
    }
    (
        changes.generation,
        changes
            .files
            .iter()
            .filter(|(_, version)| **version > previous)
            .map(|(path, version)| (path.clone(), *version))
            .collect(),
    )
}
pub(crate) fn replaced_since(ctx: &egui::Context, path: &Path, generation: u64) -> bool {
    // Only resolve paths when a new notification exists, never on every playback frame.
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    state(ctx)
        .lock()
        .unwrap()
        .files
        .get(&path)
        .is_some_and(|revision| *revision > generation)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_notifications_are_not_consumed_by_the_first_view() {
        let ctx = egui::Context::default();
        let path = PathBuf::from("action.fbx");
        let old = generation(&ctx);
        publish(&ctx, &path);
        let next = generation(&ctx);
        assert!(next > old);
        assert!(replaced_since(&ctx, &path, old));
        assert!(replaced_since(&ctx, &path, old));
        assert!(!replaced_since(&ctx, &path, next));
        assert!(!replaced_since(&ctx, Path::new("other.fbx"), old));
    }
}
