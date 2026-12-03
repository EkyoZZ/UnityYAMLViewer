use super::{SlotRendering, TEXTURES, extension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

pub(super) const ACTION_LIMIT: usize = 128;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub(super) struct Assets {
    pub textures: HashMap<usize, PathBuf>,
    pub rendering: HashMap<usize, SlotRendering>,
    pub actions: Vec<PathBuf>,
    pub skip_nearby_texture: bool,
    pub removed_actions: Vec<PathBuf>,
}

pub(super) fn cache_file(directory: &Path, model: &Path) -> PathBuf {
    let model = model.canonicalize().unwrap_or_else(|_| model.to_owned());
    let key = Sha256::digest(model.as_os_str().as_encoded_bytes());
    directory.join("fbx_preview").join(format!("{key:x}.json"))
}

pub(super) fn same_path(a: &Path, b: &Path) -> bool {
    a == b || (cfg!(windows) && a.as_os_str().eq_ignore_ascii_case(b.as_os_str()))
}

impl Assets {
    pub(super) fn load(path: &Path) -> io::Result<Self> {
        let mut assets: Self = match fs::File::open(path) {
            Ok(file) => serde_json::from_reader(io::BufReader::new(file))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        assets
            .textures
            .retain(|_, p| extension(p, TEXTURES) && p.is_file());
        assets
            .actions
            .retain(|p| extension(p, &["fbx"]) && p.is_file());
        assets.actions.truncate(ACTION_LIMIT);
        Ok(assets)
    }

    pub(super) fn save(&self, path: &Path) -> io::Result<()> {
        let _guard = crate::app_cache::mutation_guard();
        let bytes = serde_json::to_vec(self)?;
        fs::create_dir_all(path.parent().unwrap())?;
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = fs::write(&temporary, bytes).and_then(|_| fs::rename(&temporary, path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    pub(super) fn forget_action(&mut self, path: &Path, model: &Path) {
        self.actions.retain(|p| !same_path(p, path));
        if model
            .parent()
            .zip(path.parent())
            .is_some_and(|(a, b)| same_path(a, b))
            && !self.removed_actions.iter().any(|p| same_path(p, path))
        {
            self.removed_actions.push(path.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{DropTarget, Setup};
    use super::*;
    use eframe::egui;
    use std::sync::Arc;

    #[test]
    fn preview_bindings_survive_reopening_and_respect_removals() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("uyav-fbx-bindings-{}-{nonce}", std::process::id()));
        let other = root.join("other");
        fs::create_dir_all(&other).unwrap();
        let model = root.join("ivy_skin.FBX");
        let other_model = other.join("ivy_skin.FBX");
        let nearby = root.join("ivy@idle.FBX");
        let nearby_texture = root.join("ivy_t.png");
        let external = other.join("sleep.FBX");
        let custom = other.join("花.tga");
        for path in [
            &model,
            &other_model,
            &nearby,
            &nearby_texture,
            &external,
            &custom,
        ] {
            fs::write(path, []).unwrap();
        }
        let open = |model: &Path| Setup::with_cache(model, vec![], Some(cache_file(&root, model)));
        let mut setup = open(&model);
        assert_eq!(setup.request.assets.actions, [nearby.clone()]);
        assert_eq!(setup.request.assets.textures[&0], nearby_texture);

        let drop_onto = |setup: &mut Setup, target, path: &Path| {
            setup.expanded = true;
            setup.drop_targets = vec![(egui::Rect::EVERYTHING, target)];
            assert!(setup.drop_file(egui::Pos2::ZERO, path, false));
            assert!(setup.cache_error.is_none());
        };
        drop_onto(&mut setup, DropTarget::Texture(1), &custom);
        drop_onto(&mut setup, DropTarget::Action(nearby.clone()), &external);
        let previous = setup.request.assets.clone();
        setup.set_texture(0, None);
        let settings = SlotRendering {
            opaque: true,
            single_sided: true,
        };
        Arc::make_mut(&mut setup.request.assets)
            .rendering
            .insert(1, settings);
        setup.save_if_changed(&previous);
        drop(setup);

        let new_action = root.join("ivy@wave.FBX");
        fs::write(&new_action, []).unwrap();
        let mut reopened = open(&model);
        let assets = &reopened.request.assets;
        assert_eq!(assets.actions, [external.clone(), new_action.clone()]);
        assert_eq!(assets.textures.len(), 1);
        assert_eq!(assets.textures[&1], custom);
        assert!(assets.rendering[&1] == settings);
        assert!(reopened.request.action.is_none() && !reopened.playing);
        let isolated = open(&other_model);
        assert!(
            isolated.request.assets.actions.is_empty()
                && isolated.request.assets.textures.is_empty()
        );

        fs::remove_file(&external).unwrap();
        fs::remove_file(&custom).unwrap();
        reopened = open(&model);
        assert_eq!(reopened.request.assets.actions, [new_action.clone()]);
        assert!(reopened.request.assets.textures.is_empty());
        let previous = reopened.request.assets.clone();
        reopened.rescan();
        reopened.save_if_changed(&previous);
        let restored = open(&model);
        assert_eq!(restored.request.assets.actions, [new_action, nearby]);
        assert_eq!(restored.request.assets.textures[&0], nearby_texture);
        fs::remove_dir_all(root).unwrap();
    }
}
