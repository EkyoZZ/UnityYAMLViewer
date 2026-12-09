use super::{Info, SIGNATURE, chunks};
use crate::asset_viewer::{alpha_bleed, extension};
use std::{io::Cursor, path::Path};

mod tga;
pub(super) use tga::has_alpha as tga_has_alpha;

pub(super) fn available(info: &Info, path: &Path) -> bool {
    if info.animated || !info.alpha {
        return false;
    }
    match extension(path).as_str() {
        "png" => info.bytes.starts_with(SIGNATURE) && matches!(info.bytes.get(25), Some(4 | 6)),
        "tga" => info.format == "Tga",
        _ => false,
    }
}

pub(super) fn process(info: &Info, path: &Path) -> Result<Option<Vec<u8>>, String> {
    if !available(info, path) {
        return Err("Alpha Bleed requires a static image with an alpha channel".into());
    }
    if info.width > 8192 || info.height > 8192 {
        return Err("Image exceeds the 8192 px preview limit".into());
    }
    if info.format == "Tga" {
        tga::process(info)
    } else {
        png(info)
    }
}

fn png(info: &Info) -> Result<Option<Vec<u8>>, String> {
    let bytes = info.bytes.as_slice();
    let mut reader = png::Decoder::new(Cursor::new(bytes))
        .read_info()
        .map_err(|e| e.to_string())?;
    let size = reader
        .output_buffer_size()
        .filter(|&n| n <= 256 * 1024 * 1024)
        .ok_or("PNG pixel buffer too large")?;
    let mut pixels = vec![0; size];
    let frame = reader.next_frame(&mut pixels).map_err(|e| e.to_string())?;
    pixels.truncate(frame.buffer_size());
    let channels = frame.color_type.samples();
    let width = frame.width as usize;
    if frame.bit_depth == png::BitDepth::Sixteen {
        let mut samples: Vec<u16> = pixels
            .chunks_exact(2)
            .map(|p| u16::from_be_bytes([p[0], p[1]]))
            .collect();
        if !alpha_bleed::fill(&mut samples, width, channels) {
            return Ok(None);
        }
        for (dst, sample) in pixels.chunks_exact_mut(2).zip(samples) {
            dst.copy_from_slice(&sample.to_be_bytes());
        }
    } else if !alpha_bleed::fill(&mut pixels, width, channels) {
        return Ok(None);
    }
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, frame.width, frame.height);
        encoder.set_color(frame.color_type);
        encoder.set_depth(frame.bit_depth);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(&pixels)
            .map_err(|e| e.to_string())?;
    }
    // Replace image data and its (possibly deinterlaced) header in their original positions.
    let new_chunks = chunks(&encoded)?;
    let mut out = SIGNATURE.to_vec();
    let mut wrote_data = false;
    for (start, end, tag) in chunks(bytes)? {
        match &tag {
            b"IHDR" => out.extend_from_slice(&encoded[new_chunks[0].0..new_chunks[0].1]),
            b"IDAT" if !wrote_data => {
                for &(s, e, kind) in &new_chunks {
                    if &kind == b"IDAT" {
                        out.extend_from_slice(&encoded[s..e]);
                    }
                }
                wrote_data = true;
            }
            b"IDAT" | b"dSIG" => {}
            _ => out.extend_from_slice(&bytes[start..end]),
        }
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset_viewer::{
        Channel,
        image_info::{Action, State, inspect_format},
    };
    use eframe::egui;
    use std::sync::Arc;

    fn png_fixture(
        color: png::ColorType,
        depth: png::BitDepth,
        samples: &[u8],
        keyed: bool,
        animated: bool,
    ) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 3, 1);
            encoder.set_depth(depth);
            encoder.set_color(color);
            if color == png::ColorType::Indexed {
                encoder.set_palette([30, 50, 70, 0, 0, 0].as_slice());
                encoder.set_trns([255, 0].as_slice());
            } else if keyed {
                encoder.set_trns([0; 6].as_slice());
            }
            if animated {
                encoder.set_animated(1, 0).unwrap();
            }
            encoder
                .add_text_chunk("test".into(), "keep me".into())
                .unwrap();
            encoder
                .write_header()
                .unwrap()
                .write_image_data(samples)
                .unwrap();
        }
        bytes
    }

    fn tga_fixture(depth: u8, attributes: u8, encoding: u8, pixels: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; 18];
        bytes[2] = encoding;
        bytes[12] = 3;
        bytes[14] = 1;
        bytes[16] = depth;
        bytes[17] = 32 | attributes;
        bytes.extend_from_slice(pixels);
        bytes
    }

    #[test]
    fn rgb_button_uses_source_alpha_even_if_opaque() {
        use png::{BitDepth::Eight, ColorType::*};
        let ctx = egui::Context::default();
        for (path, bytes, visible) in [
            (
                "test.png",
                png_fixture(Rgba, Eight, &[255; 12], false, false),
                true,
            ),
            (
                "test.png",
                png_fixture(GrayscaleAlpha, Eight, &[255; 6], false, false),
                true,
            ),
            (
                "test.png",
                png_fixture(Rgb, Eight, &[0; 9], false, false),
                false,
            ),
            (
                "test.png",
                png_fixture(Rgb, Eight, &[0; 9], true, false),
                false,
            ),
            (
                "test.png",
                png_fixture(Indexed, Eight, &[0, 1, 1], false, false),
                false,
            ),
            (
                "test.png",
                png_fixture(Rgba, Eight, &[0; 12], false, true),
                false,
            ),
            ("test.tga", tga_fixture(32, 8, 2, &[255; 12]), true),
            ("test.tga", tga_fixture(16, 8, 3, &[255; 6]), true),
            ("test.tga", tga_fixture(24, 0, 2, &[0; 9]), false),
            ("test.tga", tga_fixture(32, 0, 2, &[0; 12]), false),
        ] {
            let path = Path::new(path);
            let info = inspect_format(Arc::new(bytes), Some(image::ImageFormat::Tga)).unwrap();
            let mut state = State {
                path: path.to_owned(),
                info: Some(info),
                ..Default::default()
            };
            for channel in [
                None,
                Some(Channel::Rgba),
                Some(Channel::A),
                Some(Channel::R),
                Some(Channel::Rgb),
            ] {
                let frame = crate::egui_compat::run_headless(&ctx, Default::default(), |ctx| {
                    crate::egui_compat::CentralPanel::default()
                        .show(ctx, |ui| state.show(ui, path, channel, true));
                });
                let shown = frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text == "Alpha Bleed"));
                assert_eq!(
                    shown,
                    visible && matches!(channel, Some(Channel::Rgb)),
                    "{}",
                    path.display()
                );
            }
        }
    }

    #[test]
    fn grayscale_16bit_bleed_preserves_samples_alpha_and_png_metadata() {
        let bytes = png_fixture(
            png::ColorType::GrayscaleAlpha,
            png::BitDepth::Sixteen,
            &[0x12, 0x34, 0, 1, 0xff, 0xff, 0, 0, 0x12, 0x36, 0xff, 0xff],
            false,
            false,
        );
        let info = inspect_format(Arc::new(bytes), None).unwrap();
        let output = process(&info, Path::new("tile.png")).unwrap().unwrap();
        let mut reader = png::Decoder::new(Cursor::new(&output)).read_info().unwrap();
        let mut pixels = [0; 12];
        let frame = reader.next_frame(&mut pixels).unwrap();
        assert_eq!(frame.bit_depth, png::BitDepth::Sixteen);
        assert_eq!(
            pixels,
            [0x12, 0x34, 0, 1, 0x12, 0x35, 0, 0, 0x12, 0x36, 0xff, 0xff]
        );
        assert_eq!(reader.info().uncompressed_latin1_text[0].text, "keep me");
        let filled = inspect_format(Arc::new(output), None).unwrap();
        assert!(process(&filled, Path::new("tile.png")).unwrap().is_none());
    }

    #[test]
    fn compressed_tga_preserves_offsets_and_metadata() {
        // An input raw packet of three BGRA pixels becomes two (different) packets.
        let mut bytes = tga_fixture(32, 8, 10, &[2, 1, 2, 3, 255, 9, 0, 0, 0, 6, 0, 0, 0]);
        let table = bytes.len() as u32;
        bytes.extend_from_slice(&18u32.to_le_bytes());
        let ext = bytes.len() as u32;
        let mut metadata = vec![0; 495];
        metadata[..2].copy_from_slice(&495u16.to_le_bytes());
        metadata[2..8].copy_from_slice(b"artist");
        metadata[490..494].copy_from_slice(&table.to_le_bytes());
        metadata[494] = 3;
        bytes.extend(metadata);
        bytes.extend_from_slice(&ext.to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(b"TRUEVISION-XFILE.\0");
        let info = inspect_format(Arc::new(bytes), Some(image::ImageFormat::Tga)).unwrap();
        let out = process(&info, Path::new("sprite.tga")).unwrap().unwrap();
        let ptr = |i| u32::from_le_bytes(out[i..i + 4].try_into().unwrap()) as usize;
        let new_ext = ptr(out.len() - 26);
        assert_ne!(new_ext, ext as usize);
        assert_eq!(&out[new_ext + 2..new_ext + 8], b"artist");
        assert_eq!(ptr(ptr(new_ext + 490)), 18);
        let decoded = image::load_from_memory_with_format(&out, image::ImageFormat::Tga)
            .unwrap()
            .to_rgba8();
        assert_eq!(decoded.as_raw(), &[3, 2, 1, 255, 3, 2, 1, 0, 3, 2, 1, 0]);
        let mut no_alpha = out;
        no_alpha[new_ext + 494] = 0;
        assert!(!tga_has_alpha(&no_alpha));
    }

    #[test]
    fn in_place_bleed_and_undo_restore_exact_source_bytes_in_both_formats() {
        let dir = std::env::temp_dir().join(format!("uyv-bleed-preview-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let ctx = egui::Context::default();
        for (name, bytes) in [
            (
                "sample.png",
                png_fixture(
                    png::ColorType::Rgba,
                    png::BitDepth::Eight,
                    &[1, 2, 3, 255, 9, 0, 0, 0, 6, 0, 0, 0],
                    false,
                    false,
                ),
            ),
            (
                "sample.tga",
                tga_fixture(32, 8, 2, &[3, 2, 1, 255, 0, 0, 9, 0, 0, 0, 6, 0]),
            ),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, &bytes).unwrap();
            let mut state = State {
                path: path.clone(),
                ..Default::default()
            };
            for action in [
                Action::Load,
                Action::Bleed,
                Action::Bleed,
                Action::Undo,
                Action::Redo,
            ] {
                state.start(&ctx, &path, action);
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                let mut refresh = false;
                while state.pending.is_some() {
                    assert!(std::time::Instant::now() < deadline);
                    let _ = crate::egui_compat::run_headless(&ctx, Default::default(), |ctx| {
                        crate::egui_compat::CentralPanel::default().show(ctx, |ui| {
                            refresh |= state.show(ui, &path, Some(Channel::Rgb), true)
                        });
                    });
                    std::thread::yield_now();
                }
                assert!(state.error.is_none(), "{:?}", state.error);
                if matches!(action, Action::Undo) {
                    assert!(refresh);
                    assert_eq!(std::fs::read(&path).unwrap(), bytes);
                } else if !matches!(action, Action::Load) {
                    assert_eq!(state.history.undo.len(), 1);
                    let image = image::open(&path).unwrap().to_rgba8();
                    assert_eq!(image.as_raw(), &[1, 2, 3, 255, 1, 2, 3, 0, 1, 2, 3, 0]);
                }
            }
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
}
