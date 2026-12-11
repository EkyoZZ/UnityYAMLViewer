//! Small scene instances for folder cards, independent of the editor preview.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) struct FolderScene {
    resource_bytes: usize,
    gpu: GpuModel,
    particles: Vec<SceneParticle>,
    center: [f32; 3],
    scale: f32,
    time: f32,
    front: bool,
    pub warnings: Vec<String>,
}
impl FolderScene {
    pub(crate) fn prepare(
        documents: &[crate::Document],
        catalog: &Arc<HashMap<String, PathBuf>>,
        stop: &AtomicBool,
    ) -> Result<Self, String> {
        if stop.load(Ordering::Relaxed) {
            return Err("Preview cancelled".into());
        }
        let mut systems = 0;
        let documents: Vec<_> = documents
            .iter()
            .filter_map(|doc| {
                let mut doc = doc.clone();
                if doc.type_name == "ParticleSystem" {
                    systems += 1;
                    if systems > 16 {
                        return None;
                    }
                    doc.text = doc
                        .text
                        .lines()
                        .map(|line| {
                            if let Some((prefix, value)) = line.split_once("maxNumParticles:") {
                                if value.trim().parse::<usize>().is_ok_and(|value| value > 256) {
                                    return format!("{prefix}maxNumParticles: 256");
                                }
                            }
                            line.to_owned()
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                        .into();
                }
                Some(doc)
            })
            .collect();
        let flags = crate::hierarchy_controls::NodeControls::default().effective(&documents);
        let (planes, mut canvas_particles, canvas_warnings) =
            crate::static_preview::thumbnail_canvas_parts(&documents, &flags, catalog, stop)?;
        let mut prepared =
            match scene_model(&documents, &flags, catalog, &mut Resources::default(), None) {
                Ok(prepared) => prepared,
                Err(_) if !planes.is_empty() || !canvas_particles.is_empty() => prepare_gpu_model(
                    Model {
                        vertex_count: 0,
                        triangles: Vec::new(),
                        materials: Vec::new(),
                        warnings: Vec::new(),
                    },
                    Vec::new(),
                    [0.; 3],
                    1.,
                ),
                Err(error) => return Err(error),
            };
        if !planes.is_empty() {
            let mut model = Model {
                vertex_count: 0,
                triangles: Vec::new(),
                materials: Vec::new(),
                warnings: Vec::new(),
            };
            for plane in planes {
                let material = model.materials.len();
                model.materials.push(Material {
                    gpu_texture: Arc::new(std::sync::OnceLock::from(plane.texture)),
                    color: plane.tint.to_srgba_unmultiplied(),
                    sorting: plane.sorting,
                    ..Default::default()
                });
                model.vertex_count += 4;
                model
                    .triangles
                    .extend([[0, 1, 2], [0, 2, 3]].map(|indices| Triangle {
                        colors: [[1.; 4]; 3],
                        uv2: [[0.; 2]; 3],
                        points: indices.map(|i| plane.points[i]),
                        uv: indices.map(|i| plane.uv[i]),
                        material,
                    }));
            }
            // Model geometry was normalized during preparation; put it back into world coordinates
            // before combining Canvas geometry and fitting one stable card camera.
            for point in prepared
                .model
                .triangles
                .iter_mut()
                .flat_map(|tri| &mut tri.points)
            {
                for axis in 0..3 {
                    point[axis] = point[axis] * prepared.scale + prepared.center[axis];
                }
            }
            append_model(&mut model, prepared.model)?;
            let (center, scale) = world_bounds(model.triangles.iter().flat_map(|tri| tri.points));
            for point in model.triangles.iter_mut().flat_map(|tri| &mut tri.points) {
                for axis in 0..3 {
                    point[axis] = (point[axis] - center[axis]) / scale;
                }
            }
            prepared = prepare_gpu_model(model, prepared.particles, center, scale);
        }
        prepared.particles.append(&mut canvas_particles);
        prepared.model.warnings.extend(canvas_warnings);
        let front = documents.iter().any(|doc| doc.type_name == "RectTransform");
        let mut result = Self {
            resource_bytes: 0,
            gpu: prepared.gpu,
            particles: prepared.particles,
            center: prepared.center,
            scale: prepared.scale,
            time: 0.,
            front,
            warnings: prepared.model.warnings,
        };
        if systems > 16 {
            result
                .warnings
                .push("Thumbnail limited to 16 particle systems".into());
        }
        if systems > 0 {
            result
                .warnings
                .push("Thumbnail limited to 256 particles per system".into());
        }
        if result.particles.len() > 16 {
            result.particles.truncate(16);
            result
                .warnings
                .push("Thumbnail limited to 16 particle systems".into());
        }
        for particle in &mut result.particles {
            particle.emitter.limit_thumbnail_particles(256);
            let mut visible_sample = None;
            for _ in 0..60 {
                if stop.load(Ordering::Relaxed) {
                    return Err("Preview cancelled".into());
                }
                particle.emitter.advance(1. / 60.);
                if particle.emitter.particle_count() > 0 {
                    visible_sample = Some(particle.emitter.clone());
                }
            }
            if particle.emitter.particle_count() == 0 {
                if let Some(sample) = visible_sample {
                    particle.emitter = sample;
                }
            }
        }
        if result.dynamic() {
            result.time = 1.;
        }
        if result.gpu.0.draws.is_empty() {
            let points: Vec<_> = result
                .particles
                .iter()
                .flat_map(|p| {
                    p.emitter
                        .draw(&p.template)
                        .vertices
                        .iter()
                        .map(|v| v.position)
                        .collect::<Vec<_>>()
                })
                .collect();
            if !points.is_empty() {
                let (center, scale) = world_bounds(points.into_iter());
                result.center = center;
                result.scale = scale * 1.25;
            }
        }
        let mut textures = std::collections::HashSet::new();
        let mut bytes = 0usize;
        for draw in result.gpu.0.draws.iter().chain(
            result
                .particles
                .iter()
                .flat_map(|p| std::iter::once(&p.template).chain(p.trail_template.iter())),
        ) {
            bytes += draw.vertices.len()
                * std::mem::size_of::<crate::render_system::scene::Vertex>()
                + draw.indices.len() * 4;
            for texture in
                std::iter::once(&draw.main_texture).chain(draw.material.textures.values())
            {
                if textures.insert(Arc::as_ptr(texture) as usize) {
                    bytes += texture.rgba.len();
                }
            }
        }
        if bytes > 64 * 1024 * 1024 {
            return Err("Prefab thumbnail resources exceed 64 MiB".into());
        }
        result.resource_bytes=bytes;
        Ok(result)
    }
    pub(crate) fn resource_bytes(&self)->usize {self.resource_bytes}
    pub(crate) fn dynamic(&self) -> bool {
        !self.particles.is_empty()
    }
    pub(crate) fn frame(
        &mut self,
        dt: f64,
    ) -> (
        Arc<crate::render_system::scene::Scene>,
        Arc<[usize]>,
        [[f32; 4]; 4],
        f32,
    ) {
        let camera = Camera::front();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(192., 192.));
        if self.particles.is_empty() {
            return (
                self.gpu.0.clone(),
                self.gpu.1.clone(),
                if self.front {
                    camera.projection(rect, true, -1.)
                } else {
                    Camera::default().projection(rect, false, -1.)
                },
                0.,
            );
        }
        self.time += dt as f32;
        for p in &mut self.particles {
            p.emitter.restart_finished_thumbnail();
            p.emitter.advance(dt);
        }
        let mut draws: Vec<_> = self
            .gpu
            .2
            .iter()
            .copied()
            .zip(self.gpu.0.draws.iter().cloned())
            .collect();
        for p in &self.particles {
            let main = p.emitter.draw(&p.template);
            let trail = p
                .trail_template
                .as_ref()
                .map(|t| p.emitter.draw_trails(t, [[1., 0., 0.], [0., 1., 0.]]));
            for mut draw in std::iter::once(main).chain(trail) {
                if draw.indices.is_empty() {
                    continue;
                }
                for axis in 0..3 {
                    draw.object_to_world[axis][axis] = 1. / self.scale;
                    draw.object_to_world[axis][3] = -self.center[axis] / self.scale;
                }
                draws.push((p.sorting, draw));
            }
        }
        let (scene, groups) = sorted_scene(draws);
        (scene, groups, camera.projection(rect, true, -1.), self.time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plain_canvas_image_produces_a_cached_static_scene_without_external_assets() {
        let documents = crate::parse_unity_yaml(
            "--- !u!1 &1\nGameObject:\n  m_Name: Card\n  m_IsActive: 1\n--- !u!224 &2\nRectTransform:\n  m_GameObject: {fileID: 1}\n  m_Father: {fileID: 0}\n  m_LocalPosition: {x: 0, y: 0, z: 0}\n  m_LocalRotation: {x: 0, y: 0, z: 0, w: 1}\n  m_LocalScale: {x: 1, y: 1, z: 1}\n  m_AnchorMin: {x: 0.5, y: 0.5}\n  m_AnchorMax: {x: 0.5, y: 0.5}\n  m_AnchoredPosition: {x: 0, y: 0}\n  m_SizeDelta: {x: 100, y: 50}\n  m_Pivot: {x: 0.5, y: 0.5}\n--- !u!114 &3\nMonoBehaviour:\n  m_GameObject: {fileID: 1}\n  m_Enabled: 1\n  m_Script: {fileID: 11500000, guid: fe87c0e1cc204ed48ad3b37840f39efc, type: 3}\n  m_Color: {r: 1, g: 0, b: 0, a: 1}\n  m_Sprite: {fileID: 0}\n  m_Type: 0\n  m_FillCenter: 1\n",
        );
        let mut scene = FolderScene::prepare(
            &documents,
            &Arc::new(HashMap::new()),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(!scene.dynamic());
        assert!(scene.front);
        let first = scene.frame(0.);
        let second = scene.frame(0.);
        assert!(!first.0.draws.is_empty());
        assert!(Arc::ptr_eq(&first.0, &second.0));
        assert!(first.2.iter().flatten().all(|value| value.is_finite()));
    }
}
