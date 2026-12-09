//! Verify actual color glyphs and mixed-text editing through the application's font setup.
#[cfg(target_os = "windows")]
#[test]
fn color_emoji_survive_proportional_monospace_and_text_edit() {
    use eframe::egui;
    assert!(
        std::path::Path::new(r"C:\Windows\Fonts\seguiemj.ttf").exists(),
        "Windows emoji font required for this platform regression"
    );
    let ctx = egui::Context::default();
        crate::theme::install(&ctx);
    super::configure_system_fonts(&ctx);
    let mut input = "中文 😀🎉 👍🏽 👨‍👩‍👧‍👦 ❤️ English".to_owned();
    for _ in 0..2 {
        let mut output = ctx.run_ui(Default::default(), |ui| {
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                let galley = ui.fonts_mut(|fonts| {
                    fonts.layout_no_wrap(
                        input.clone(),
                        egui::FontId::new(24., family),
                        egui::Color32::WHITE,
                    )
                });
                let colored = galley
                    .rows
                    .iter()
                    .flat_map(|row| &row.glyphs)
                    .filter(|glyph| glyph.is_color)
                    .count();
                assert!(colored >= 4, "expected shaped color emoji, got {colored}");
                assert!(galley.size().x.is_finite() && galley.size().y > 0.);
            }
            ui.add(egui::TextEdit::multiline(&mut input));
        });
        output.textures_delta.clear();
    }
    assert_eq!(input, "中文 😀🎉 👍🏽 👨‍👩‍👧‍👦 ❤️ English");
    let image = ctx.fonts(|fonts| fonts.image());
    assert!(
        image
            .pixels
            .iter()
            .any(|pixel| pixel.a() > 0 && pixel.r() != pixel.g()),
        "font atlas must contain colored pixels"
    );
}

#[cfg(target_os = "windows")]
#[test]
fn emoji_baseline_adjustment_preserves_layout_and_improves_ink_alignment() {
    use eframe::egui;
    fn measure(adjusted: bool, size: f32, family: egui::FontFamily) -> (egui::Vec2, f32) {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        super::configure_system_fonts(&ctx);
        if !adjusted {
            let mut definitions = ctx
                .data(|data| {
                    data.get_temp::<egui::FontDefinitions>(egui::Id::new("viewer_font_definitions"))
                })
                .unwrap();
            std::sync::Arc::make_mut(
                definitions.font_data.get_mut("system_color_emoji").unwrap(),
            )
            .tweak
            .y_offset_factor = 0.;
            std::sync::Arc::make_mut(definitions.font_data.get_mut("system_color_emoji").unwrap()).tweak.y_offset=0.;
            ctx.set_fonts(definitions);
        }
        let mut result = None;
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let galley = ui.fonts_mut(|fonts| {
                fonts.layout_no_wrap(
                    "中😀A".into(),
                    egui::FontId::new(size, family.clone()),
                    egui::Color32::WHITE,
                )
            });
            let image = ui.fonts(|fonts| fonts.image());
            let ink_bottom = |character| {
                let glyph = galley.rows[0]
                    .glyphs
                    .iter()
                    .find(|glyph| glyph.chr == character)
                    .unwrap();
                let uv = glyph.uv_rect;
                let bottom = (uv.min[1]..uv.max[1])
                    .rev()
                    .find(|y| {
                        (uv.min[0]..uv.max[0]).any(|x| {
                            image.pixels[usize::from(*y) * image.size[0] + usize::from(x)].a() >= 64
                        })
                    })
                    .unwrap();
                glyph.pos.y
                    + uv.offset.y
                    + f32::from(bottom - uv.min[1] + 1) * uv.size.y
                        / f32::from(uv.max[1] - uv.min[1])
            };
            result = Some((galley.size(), ink_bottom('😀') - ink_bottom('中')));
        });
        output.textures_delta.clear();
        result.unwrap()
    }
    for size in [12., 16., 24., 32.] {
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let (before_size, before_gap) = measure(false, size, family.clone());
            let (after_size, after_gap) = measure(true, size, family.clone());
            assert_eq!(
                before_size, after_size,
                "font tweak must not change wrapping or line height"
            );
            println!("{family:?} {size}: emoji ink bottom gap {before_gap:.2} -> {after_gap:.2}");
            assert!(
                after_gap.abs() <= before_gap.abs() + 0.5,
                "alignment worsened at {size}: {before_gap} -> {after_gap}"
            );
            assert!(
                after_gap.abs() <= 1.25,
                "emoji ink must align with CJK text at {size}: {after_gap}"
            );
        }
    }
}

// Diagnostic sample uses the actual shaped glyph atlas; no font-family or size substitution.
#[cfg(target_os="windows")]
#[test]
#[ignore = "Manual glyph-atlas comparison artifact generator"]
fn render_small_text_comparison_samples(){
    use eframe::egui;
    for (name,gamma,hinting) in [("new-default",false,true),("legacy-gamma",true,true),("legacy-unhinted",true,false)]{
        let ctx=egui::Context::default();super::configure_system_fonts(&ctx);
        ctx.style_mut_of(egui::Theme::Dark,|style|{style.visuals.text_options.font_hinting=hinting;if gamma{style.visuals.text_options.color_transfer_function=egui::epaint::FontColorTransferFunction::Gamma(0.55);}});
        let mut canvas=image::RgbaImage::from_pixel(600,140,image::Rgba([38,40,51,255]));
        let mut output=ctx.run_ui(Default::default(),|ui|{
            for (line,size) in [10.,12.,14.,16.].into_iter().enumerate(){
                let galley=ui.fonts_mut(|fonts|fonts.layout_no_wrap("支持 * 和 ?，多个规则用分号分隔。不影响其他目录；仅隐藏文件。ABC 012345".into(),egui::FontId::proportional(size),egui::Color32::WHITE));
                let atlas=ui.fonts(|fonts|fonts.image());
                for glyph in &galley.rows[0].glyphs{
                    let uv=glyph.uv_rect;
                    let origin=egui::vec2(8.,8.+line as f32*31.)+glyph.pos.to_vec2()+uv.offset;
                    for y in uv.min[1]..uv.max[1]{for x in uv.min[0]..uv.max[0]{
                        let px=origin.x.round() as i32+i32::from(x-uv.min[0]);let py=origin.y.round() as i32+i32::from(y-uv.min[1]);
                        if px<0||py<0||px>=600||py>=140{continue;}
                        let alpha=atlas.pixels[usize::from(y)*atlas.size[0]+usize::from(x)].a() as f32/255.;
                        let dst=canvas.get_pixel_mut(px as u32,py as u32);
                        for (c,fg) in [245.,246.,250.].into_iter().enumerate(){dst[c]=(fg*alpha+f32::from(dst[c])*(1.-alpha)).round() as u8;}
                    }}
                }
            }
        });output.textures_delta.clear();
        std::fs::create_dir_all("target/font-comparison").unwrap();canvas.save(format!("target/font-comparison/{name}.png")).unwrap();
    }
}
