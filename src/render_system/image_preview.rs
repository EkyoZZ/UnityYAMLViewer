//! Display filtering for raster previews and editing canvases. The texture contains
//! gamma-premultiplied RGBA, including its mipmaps, so transparent edges stay clean.
use super::{gpu::Gpu, scene};
use eframe::{
    egui,
    glow::{self, HasContext},
};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, Ordering},
};
mod fallback;

#[derive(Clone)]
pub(crate) struct CanvasTexture(Arc<Image>);

struct Image {
    texture: Arc<scene::Texture>,
    alpha_view: OnceLock<CanvasTexture>,
    fallback: OnceLock<std::sync::Mutex<fallback::Cache>>,
    failed: AtomicBool,
}

static RELEASED_IMAGES: AtomicBool = AtomicBool::new(false);

impl Drop for Image {
    fn drop(&mut self) {
        RELEASED_IMAGES.store(true, Ordering::Relaxed);
    }
}

pub(super) fn install_cleanup(ctx: &egui::Context) {
    ctx.on_end_pass(
        "canvas texture cleanup",
        Arc::new(|ctx| {
            if RELEASED_IMAGES.swap(false, Ordering::Relaxed) {
                // Last view closed or edited. Delete stale GL resources with the
                // context current, even if no canvas remains in the next frame.
                ctx.layer_painter(egui::LayerId::background())
                    .add(egui::PaintCallback {
                        rect: egui::Rect::from_min_size(
                            ctx.screen_rect().min,
                            egui::Vec2::splat(1.),
                        ),
                        callback: Arc::new(eframe::egui_glow::CallbackFn::new(|_, _| {
                            if let Some(gpu) = super::GPU.lock().unwrap().as_mut() {
                                unsafe {
                                    gpu.release_unused_textures();
                                }
                            }
                        })),
                    });
            }
        }),
    );
}

struct Placement {
    origin: egui::Vec2,
    scale: egui::Vec2,
    region: egui::Rect,
}

impl Placement {
    fn new(rect: egui::Rect, uv: egui::Rect, dims: egui::Vec2, dpi: f32) -> Self {
        let region = egui::Rect::from_min_max(
            (uv.min.to_vec2() * dims).to_pos2(),
            (uv.max.to_vec2() * dims).to_pos2(),
        );
        let mut scale = rect.size() * dpi / region.size();
        let mut origin = rect.min.to_vec2() * dpi;
        // Fit/layout can lose a few ulps converting through logical points.
        for axis in 0..2 {
            if (scale[axis] - 1.).abs() < 0.00001 {
                scale[axis] = 1.;
                origin[axis] = origin[axis].round();
            } else if (scale[axis] - 2.).abs() < 0.00001 {
                scale[axis] = 2.;
            }
        }
        Self {
            origin,
            scale,
            region,
        }
    }
}

impl CanvasTexture {
    pub fn new(image: egui::ColorImage) -> Self {
        Self::with_repeat(image, false)
    }

    pub fn with_repeat(image: egui::ColorImage, repeat: bool) -> Self {
        let texture = scene::Texture {
            size: image.size.map(|v| v as u32),
            rgba: Arc::from(image.as_raw()),
            revision: 0,
            repeat: [repeat; 2],
        };
        Self(Arc::new(Image {
            texture: Arc::new(texture),
            alpha_view: OnceLock::new(),
            fallback: OnceLock::new(),
            failed: AtomicBool::new(false),
        }))
    }

    pub fn size(&self) -> [usize; 2] {
        self.0.texture.size.map(|v| v as usize)
    }

    /// Alpha survives premultiplication unchanged. Cache its opaque grayscale
    /// view alongside this texture so switching channels never reloads an image.
    pub(crate) fn alpha_view(&self) -> &Self {
        self.0.alpha_view.get_or_init(|| {
            let pixels = self
                .0
                .texture
                .rgba
                .chunks_exact(4)
                .map(|p| egui::Color32::from_gray(p[3]))
                .collect();
            Self::new(egui::ColorImage {
                size: self.size(),
                pixels,
            })
        })
    }

    pub fn size_vec2(&self) -> egui::Vec2 {
        let [w, h] = self.0.texture.size;
        egui::vec2(w as f32, h as f32)
    }

    pub fn paint(&self, painter: &egui::Painter, rect: egui::Rect) {
        self.paint_region(
            painter,
            rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            egui::Color32::WHITE,
        );
    }

    pub fn paint_region(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        uv: egui::Rect,
        tint: egui::Color32,
    ) {
        let visible = rect.intersect(painter.clip_rect());
        if !visible.is_positive() || !uv.is_positive() {
            return;
        }
        let placement = Placement::new(rect, uv, self.size_vec2(), painter.pixels_per_point());
        let image = self.0.clone();
        if image.failed.load(Ordering::Relaxed) || !super::available() {
            image
                .fallback
                .get_or_init(Default::default)
                .lock()
                .unwrap()
                .paint(painter, visible, &placement, tint, &image.texture);
            return;
        }
        let ctx = painter.ctx().clone();
        painter.add(egui::PaintCallback {
            rect: visible,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, _| {
                if let Some(gpu) = super::GPU.lock().unwrap().as_mut() {
                    if let Err(error) = unsafe { draw(gpu, &image.texture, info, &placement, tint) }
                    {
                        if !image.failed.swap(true, Ordering::Relaxed) {
                            log::warn!("Canvas display: {error}");
                        }
                        ctx.request_repaint();
                    }
                }
            })),
        });
    }
}

pub(super) fn program() -> Arc<scene::Program> {
    Arc::new(scene::Program {
        pipeline: scene::UnityPipeline::BuiltIn,
        revision: 1,
        vertex: Arc::from(
            "#version 330 core\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0.,1.);}",
        ),
        fragment: Arc::from(include_str!("canvas.frag")),
    })
}

pub(super) struct Bindings {
    program: glow::Program,
    vao: glow::VertexArray,
    placement: Option<glow::UniformLocation>,
    region: Option<glow::UniformLocation>,
    tint: Option<glow::UniformLocation>,
}

impl Bindings {
    pub(super) unsafe fn new(gl: &glow::Context, program: glow::Program) -> Result<Self, String> {
        unsafe {
            // The single sampler uses texture unit zero (the GL default).
            Ok(Self {
                program,
                vao: gl.create_vertex_array()?,
                placement: gl.get_uniform_location(program, "placement"),
                region: gl.get_uniform_location(program, "region"),
                tint: gl.get_uniform_location(program, "tint"),
            })
        }
    }

    pub(super) unsafe fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
        }
    }
}

unsafe fn draw(
    gpu: &mut Gpu,
    source: &Arc<scene::Texture>,
    info: egui::PaintCallbackInfo,
    placement: &Placement,
    tint: egui::Color32,
) -> Result<(), String> {
    let viewport = info.viewport_in_pixels();
    if viewport.width_px <= 0 || viewport.height_px <= 0 {
        return Ok(());
    }
    // gl_FragCoord uses a bottom-left origin. Use the original image rectangle,
    // not the rounded or clipped GL viewport, so pan and wipe never change sampling.
    let Placement {
        origin,
        scale,
        region,
    } = placement;
    let top = info.screen_size_px[1] as f32 - origin.y;
    unsafe {
        let (gl, bindings, texture) = gpu.canvas_resources(source)?;
        gl.use_program(Some(bindings.program));
        gl.bind_vertex_array(Some(bindings.vao));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_sampler(0, None);
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.uniform_4_f32(bindings.placement.as_ref(), origin.x, top, scale.x, scale.y);
        gl.uniform_4_f32(
            bindings.region.as_ref(),
            region.left(),
            region.top(),
            region.right(),
            region.bottom(),
        );
        let [r, g, b, a] = tint.to_array().map(|v| v as f32 / 255.);
        gl.uniform_4_f32(bindings.tint.as_ref(), r, g, b, a);
        // egui_glow has already set the viewport, scissor and premultiplied blending.
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repetitions_and_cropped_frames_use_screen_pixels_per_texel() {
        let dims = egui::vec2(128., 64.);
        let rect = egui::Rect::from_min_size(egui::pos2(3.2, 7.8), dims * 2.);
        let uv = |w, h| egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(w, h));
        assert_eq!(
            Placement::new(rect, uv(1., 1.), dims, 1.5).scale,
            egui::Vec2::splat(3.)
        );
        let repeat = Placement::new(rect, uv(3., 3.), dims, 1.5);
        assert_eq!(repeat.scale, egui::Vec2::splat(1.));
        assert_eq!(repeat.origin, egui::vec2(5., 12.));
        assert_eq!(
            Placement::new(rect, uv(0.5, 0.5), dims, 1.5).scale,
            egui::Vec2::splat(6.)
        );
    }
    #[test]
    fn transparent_hidden_white_never_creates_a_bright_fringe() {
        let opaque = crate::asset_viewer::preview_color([60, 160, 20, 255]);
        let transparent = crate::asset_viewer::preview_color([255, 255, 255, 0]);
        assert_eq!(transparent.to_array(), [0; 4]);
        for weight in [0.0_f32, 0.1, 0.25, 0.5, 0.75, 1.0] {
            let sampled = std::array::from_fn::<_, 4, _>(|i| {
                opaque.to_array()[i] as f32 * weight
                    + transparent.to_array()[i] as f32 * (1.0 - weight)
            });
            for c in 0..3 {
                assert!(sampled[c] <= sampled[3]);
                assert!((sampled[c] - opaque.to_array()[c] as f32 * weight).abs() < 0.001);
            }
        }
        // Contrast the old sRGB filtering path at a 50% opaque-white edge.
        let old_gamma = 1.055_f32 * 0.5_f32.powf(1.0 / 2.4) - 0.055;
        assert!(old_gamma > 0.7);
        assert!(old_gamma > 0.5);
    }
    #[test]
    fn partial_alpha_is_not_multiplied_twice() {
        let color = crate::asset_viewer::preview_color([200, 100, 50, 128]);
        let image = CanvasTexture::new(egui::ColorImage {
            size: [1, 1],
            pixels: vec![color],
        });
        assert_eq!(&*image.0.texture.rgba, &[100, 50, 25, 128]);
    }
    #[test]
    fn alpha_preview_is_opaque_grayscale_and_reuses_its_texture() {
        let samples = [0, 1, 127, 128, 254, 255];
        let pixels = samples
            .map(|a| crate::asset_viewer::preview_color([200, 40, 90, a]))
            .to_vec();
        let image = CanvasTexture::new(egui::ColorImage {
            size: [3, 2],
            pixels,
        });
        let original = image.0.texture.rgba.clone();
        let alpha = image.alpha_view();
        assert_eq!(alpha.size(), image.size());
        for (pixel, a) in alpha.0.texture.rgba.chunks_exact(4).zip(samples) {
            assert_eq!(pixel, [a, a, a, 255]);
        }
        assert!(Arc::ptr_eq(&alpha.0, &image.alpha_view().0));
        assert_eq!(image.0.texture.rgba, original);
    }
}
