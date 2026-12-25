use super::*;
use spine38::controller::SkeletonController as Controller38;
use spine42::controller::SkeletonController as Controller42;

pub(super) enum Controller {
    V38(Controller38),
    V42(Controller42),
}

pub(super) struct Loaded {
    pub controller: Controller,
    pub animations: Vec<(String, f32)>,
    pub skins: Vec<String>,
    pub pages: Vec<PathBuf>,
    pub premultiplied: bool,
}

pub(super) struct Mesh {
    pub vertices: Vec<[f32; 2]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u16>,
    pub color: Tint,
    pub special: bool,
    pub path: Option<PathBuf>,
}

pub(super) struct Tint {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

// Keep all atlas, skeleton and animation state objects in their own runtime.
macro_rules! backend {
    ($module:ident, $runtime:ident, $variant:ident, $pma:expr) => {
        mod $module {
            use super::*;
            use $runtime::{
                AnimationStateData, Atlas, BlendMode, SkeletonBinary, SkeletonJson,
                controller::SkeletonController,
            };

            pub(super) fn load(
                bytes: &[u8],
                json: bool,
                file: &Path,
                scale: f32,
            ) -> Result<Loaded, String> {
                let atlas = Arc::new(Atlas::new_from_file(file).map_err(|e| e.to_string())?);
                let premultiplied = ($pma)(&atlas);
                let mut pages = vec![];
                for page in atlas.pages() {
                    // The texture callbacks own a PathBuf for the lifetime of the atlas.
                    pages.push(
                        unsafe { page.renderer_object().get::<PathBuf>().cloned() }
                            .ok_or("缺少贴图路径")?,
                    );
                }
                let data = if json {
                    let mut loader = SkeletonJson::new(atlas);
                    loader.set_scale(scale);
                    loader.read_skeleton_data(bytes)
                } else {
                    let mut loader = SkeletonBinary::new(atlas);
                    loader.set_scale(scale);
                    loader.read_skeleton_data(bytes)
                }
                .map_err(|e| e.to_string())?;
                let animations = data
                    .animations()
                    .map(|a| (a.name().to_owned(), a.duration()))
                    .collect();
                let skins = data.skins().map(|s| s.name().to_owned()).collect();
                let data = Arc::new(data);
                let state = Arc::new(AnimationStateData::new(data.clone()));
                let controller = Controller::$variant(SkeletonController::new(data, state));
                Ok(Loaded {
                    controller,
                    animations,
                    skins,
                    pages,
                    premultiplied,
                })
            }

            pub(super) fn meshes(controller: &mut SkeletonController) -> Vec<Mesh> {
                controller
                    .renderables()
                    .into_iter()
                    .map(|mesh| {
                        let c = mesh.color;
                        let d = mesh.dark_color;
                        // Clone while the controller still owns the atlas.
                        let path = mesh
                            .attachment_renderer_object
                            .map(|ptr| unsafe { (&*ptr.cast::<PathBuf>()).clone() });
                        Mesh {
                            vertices: mesh.vertices,
                            uvs: mesh.uvs,
                            indices: mesh.indices,
                            color: Tint {
                                r: c.r,
                                g: c.g,
                                b: c.b,
                                a: c.a,
                            },
                            special: mesh.blend_mode != BlendMode::Normal
                                || d.r != 0.0
                                || d.g != 0.0
                                || d.b != 0.0,
                            path,
                        }
                    })
                    .collect()
            }
        }
    };
}

backend!(legacy, spine38, V38, |_: &spine38::Atlas| true);
backend!(modern, spine42, V42, |atlas: &spine42::Atlas| atlas
    .pages()
    .next()
    .is_some_and(|page| page.pma()));

pub(super) fn load(bytes: &[u8], file: &Path, scale: f32) -> Result<Loaded, String> {
    callbacks();
    // A binary hash may itself begin with '{'. Prefer a valid binary header.
    let (version, json) = match binary_header(bytes) {
        Ok((v, offset)) if v.starts_with("4.") || v.starts_with("3.8.") => {
            // Bounds, optional 4.x reference scale, and nonessential flag.
            let fields = if v.starts_with("4.") { 21 } else { 17 };
            if bytes.len() < offset + fields {
                return Err("Spine 骨骼文件头不完整".into());
            }
            (v.to_owned(), false)
        }
        _ if bytes.iter().copied().find(|b| !b.is_ascii_whitespace()) == Some(b'{') => {
            (json_version(bytes)?, true)
        }
        other => (other?.0.to_owned(), false),
    };
    if version.starts_with("3.8.") {
        legacy::load(bytes, json, file, scale)
    } else if version.starts_with("4.2.") {
        modern::load(bytes, json, file, scale)
    } else {
        Err(format!("仅支持 Spine 3.8 和 4.2，当前资源：{version}"))
    }
}

macro_rules! dispatch {
    ($self:expr, $c:ident, $body:expr) => {
        match $self {
            Controller::V38($c) => $body,
            Controller::V42($c) => $body,
        }
    };
}

impl Controller {
    pub fn update(&mut self, delta: f32) {
        match self {
            Self::V38(c) => c.update(delta),
            Self::V42(c) => c.update(
                delta,
                if delta == 0.0 {
                    spine42::Physics::Reset
                } else {
                    spine42::Physics::Update
                },
            ),
        }
    }

    pub fn renderables(&mut self) -> Vec<Mesh> {
        match self {
            Self::V38(c) => legacy::meshes(c),
            Self::V42(c) => modern::meshes(c),
        }
    }

    pub fn set_skin_by_name(&mut self, skin: &str) -> Result<(), String> {
        dispatch!(
            self,
            c,
            c.skeleton.set_skin_by_name(skin).map_err(|e| e.to_string())
        )
    }

    pub fn reset(&mut self) {
        dispatch!(self, c, {
            c.animation_state.clear_tracks();
            c.skeleton.set_to_setup_pose();
        })
    }

    pub fn animate(
        &mut self,
        track: usize,
        name: &str,
        looping: bool,
        time: f32,
    ) -> Result<(), String> {
        dispatch!(self, c, {
            let mut entry = c
                .animation_state
                .set_animation_by_name(track, name, looping)
                .map_err(|e| e.to_string())?;
            entry.set_mix_duration(0.0);
            entry.set_track_time(time);
            Ok(())
        })
    }
}
