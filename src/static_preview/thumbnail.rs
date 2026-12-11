//! Bounded Canvas geometry for folder snapshots; shares layout and sprite slicing.
use super::*;
pub(crate) fn canvas_parts(
    documents: &[Document],
    flags: &HashMap<String, crate::hierarchy_controls::Flags>,
    catalog: &Arc<HashMap<String, PathBuf>>,
    stop: &std::sync::atomic::AtomicBool,
) -> Result<
    (
        Vec<crate::model_preview::ScenePlane>,
        Vec<crate::model_preview::SceneParticle>,
        Vec<String>,
    ),
    String,
> {
    use crate::ui_preview::Graphic;
    if !documents
        .iter()
        .any(|doc| doc.type_name == "Canvas" || crate::ui_preview::graphic(doc).is_some())
    {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }
    let objects: HashMap<_, _> = documents
        .iter()
        .filter(|d| d.type_name == "GameObject")
        .map(|d| (d.file_id.as_str(), d))
        .collect();
    let transforms: HashMap<_, _> = documents
        .iter()
        .filter(|d| matches!(d.type_name.as_str(), "RectTransform" | "Transform"))
        .map(|d| (d.file_id.as_str(), d))
        .collect();
    let by_object: HashMap<_, _> = transforms
        .values()
        .filter_map(|d| Some((d.game_object.as_deref()?, d.file_id.as_str())))
        .collect();
    let viewport = documents
        .iter()
        .find(|d| field(&d.text, "m_ReferenceResolution").is_some())
        .map(|doc| {
            vector(
                &doc.text,
                "m_ReferenceResolution",
                &["x", "y"],
                &[1920., 1080.],
            )
        })
        .filter(|v| v.iter().all(|v| v.is_finite() && *v > 0.))
        .map(|v| [v[0], v[1]])
        .unwrap_or([1920., 1080.]);
    let mut layouts = HashMap::new();
    crate::ui_preview::seed_screen_canvases(documents, viewport, &mut layouts);
    let order = crate::ui_preview::hierarchy_order(documents);
    let mut cache = ScenePlaneCache::default();
    let mut planes = Vec::new();
    let mut warnings = Vec::new();
    let mut bytes = 0usize;
    for doc in documents {
        if stop.load(std::sync::atomic::Ordering::Relaxed) {
            return Err("Preview cancelled".into());
        }
        let Some(kind) = crate::ui_preview::graphic(doc) else {
            continue;
        };
        if matches!(kind, Graphic::Text | Graphic::Tmp) {
            warnings.push("Thumbnail does not render Canvas text".into());
            continue;
        }
        let Some(object) = doc.game_object.as_deref() else {
            continue;
        };
        if flags.get(object).is_some_and(|f| !f.visible) || number(&doc.text, "m_Enabled", 1.) == 0.
        {
            continue;
        }
        let Some(transform) = by_object.get(object) else {
            continue;
        };
        let Some(layout) = crate::ui_preview::layout(
            transform,
            &transforms,
            &objects,
            viewport,
            &mut layouts,
            &mut HashSet::new(),
        ) else {
            continue;
        };
        let raw = kind == Graphic::RawImage;
        let mode = if raw {
            0
        } else {
            number(&doc.text, "m_Type", 0.) as i64
        };
        let fill_method = number(&doc.text, "m_FillMethod", 0.) as i64;
        if mode == 2 || (mode == 3 && fill_method > 1) {
            warnings.push("Thumbnail does not support this Canvas Image mode".into());
            continue;
        }
        let image = UiImage {
            size: layout.size,
            pivot: layout.pivot,
            mode,
            raw,
            fill_center: number(&doc.text, "m_FillCenter", 1.) != 0.,
            preserve_aspect: number(&doc.text, "m_PreserveAspect", 0.) != 0.,
            ppu_multiplier: number(&doc.text, "m_PixelsPerUnitMultiplier", 1.).max(0.001),
            reference_ppu: 100.,
            uv_rect: vector(
                &doc.text,
                "m_UVRect",
                &["x", "y", "width", "height"],
                &[0., 0., 1., 1.],
            )
            .try_into()
            .unwrap(),
            fill: number(&doc.text, "m_FillAmount", 1.).clamp(0., 1.),
            fill_method,
            fill_origin: number(&doc.text, "m_FillOrigin", 0.) as i64,
        };
        let source =
            field(&doc.text, if raw { "m_Texture" } else { "m_Sprite" }).unwrap_or("{fileID: 0}");
        let id = reference(source, "fileID").unwrap_or_else(|| "0".into());
        let texture_path =
            reference(source, "guid").and_then(|guid| catalog.get(&guid.to_ascii_lowercase()));
        let (texture, region) = if id == "0" {
            (
                Arc::new(crate::render_system::scene::Texture {
                    size: [1, 1],
                    rgba: Arc::from([255u8; 4]),
                    revision: 1,
                    repeat: [false; 2],
                }),
                Region {
                    rect: [0., 0., 1., 1.],
                    pivot: [0.5, 0.5],
                    ppu: 100.,
                    border: [0.; 4],
                },
            )
        } else if let Some(path) = texture_path {
            let (texture, meta) = cache.load(path)?;
            let region = if raw {
                Region {
                    rect: [0., 0., texture.size[0] as f64, texture.size[1] as f64],
                    pivot: [0.5, 0.5],
                    ppu: 100.,
                    border: [0.; 4],
                }
            } else {
                region(&meta, &id, texture.size.map(|s| s as usize))
                    .ok_or("Canvas Sprite region missing")?
            };
            (texture, region)
        } else {
            warnings.push(format!("Canvas texture missing: {}", doc.file_id));
            continue;
        };
        bytes += texture.rgba.len();
        if bytes > 64 * 1024 * 1024 {
            return Err("Canvas thumbnail textures exceed 64 MiB".into());
        }
        if field(&doc.text, "m_Material")
            .is_some_and(|v| reference(v, "fileID").is_some_and(|id| id != "0"))
        {
            warnings.push("Canvas thumbnail uses basic Image material".into());
        }
        let color = tint(&doc.text, "m_Color").gamma_multiply(crate::ui_preview::opacity(
            transform,
            documents,
            &transforms,
        ) as f32);
        let sorting = (1_000_000_000, *order.get(object).unwrap_or(&0));
        let sprite = Sprite {
            baked: None,
            ui: Some(image.clone()),
            component: doc.file_id.clone(),
            selectable: false,
            name: doc.file_id.clone(),
            path: texture_path.cloned().unwrap_or_default(),
            id,
            spatial: layout.matrix,
            matrix: layout.matrix.into(),
            tint: color,
            flip: [false; 2],
            order: (sorting.0, sorting.1, 0),
        };
        for quad in ui_quads(
            &sprite,
            &image,
            &region,
            egui::TextureId::default(),
            texture.size.map(|s| s as usize),
        ) {
            planes.push(crate::model_preview::ScenePlane {
                texture: texture.clone(),
                points: quad.points.map(|p| [p[0] as f32, p[1] as f32, 0.]),
                uv: quad.uv.map(|uv| [uv.x, 1. - uv.y]),
                tint: color,
                sorting,
            });
        }
    }
    let world_owners: HashSet<_> = world_particle_documents(documents, catalog)
        .into_iter()
        .filter(|d| d.type_name == "ParticleSystem")
        .filter_map(|d| d.game_object)
        .collect();
    let canvas_docs = preview_particle_documents(documents, catalog, true);
    let prepared = prepare(&canvas_docs, flags, Some(catalog), stop, 1, None, true);
    let (templates, issues) =
        world::canvas_particle_materials(&prepared.sprites, &canvas_docs, Some(catalog));
    warnings.extend(issues);
    let mut particles = Vec::new();
    for mut emitter in prepared.particles {
        let Some(renderer) = documents.iter().find(|d| d.file_id == emitter.id) else {
            continue;
        };
        let Some(object) = renderer
            .game_object
            .as_deref()
            .filter(|object| !world_owners.contains(*object))
        else {
            continue;
        };
        let Some(transform) = by_object.get(object) else {
            continue;
        };
        let Some(layout) = crate::ui_preview::layout(
            transform,
            &transforms,
            &objects,
            viewport,
            &mut layouts,
            &mut HashSet::new(),
        ) else {
            continue;
        };
        let Some(template) = templates
            .as_ref()
            .and_then(|scene| {
                scene
                    .draws
                    .iter()
                    .find(|draw| draw.component.as_ref() == emitter.id)
            })
            .cloned()
        else {
            continue;
        };
        emitter.canvas_transform(layout.matrix);
        let trail_template = templates
            .as_ref()
            .and_then(|scene| {
                scene
                    .draws
                    .iter()
                    .find(|draw| draw.component.as_ref() == format!("{}::trail", emitter.id))
            })
            .cloned();
        particles.push(crate::model_preview::SceneParticle {
            emitter,
            template,
            trail_template,
            sorting: (1_000_000_000, *order.get(object).unwrap_or(&0)),
            origin: [
                layout.matrix.0[0][3] as f32,
                layout.matrix.0[1][3] as f32,
                0.,
            ],
        });
    }
    if documents.iter().any(|d| {
        field(&d.text, "m_ShowMaskGraphic").is_some() || field(&d.text, "m_Softness").is_some()
    }) {
        warnings.push("Canvas thumbnail does not apply UI masks".into());
    }
    warnings.sort();
    warnings.dedup();
    Ok((planes, particles, warnings))
}
