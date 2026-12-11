//! Read-only PSD/PSB composite preview, with bounded row-sampled thumbnails.
use std::{
    io::{Read, Seek, SeekFrom},
    path::Path,
};

pub fn load(path: &Path) -> Result<image::RgbaImage, String> {
    decode(std::fs::File::open(path).map_err(|error| error.to_string())?)
}
pub(crate) fn load_bounded(
    path: &Path,
    width: u32,
    height: u32,
) -> Result<image::RgbaImage, String> {
    decode_sized(
        std::fs::File::open(path).map_err(|error| error.to_string())?,
        Some([width.max(1), height.max(1)]),
    )
}

struct Reader<R> {
    input: R,
    length: u64,
}
impl<R: Read + Seek> Reader<R> {
    fn bytes(&mut self, count: usize) -> Result<Vec<u8>, String> {
        if count as u64 > self.length.saturating_sub(self.position()?) {
            return Err("Truncated PSD/PSB data".into());
        }
        let mut bytes = vec![0; count];
        self.input
            .read_exact(&mut bytes)
            .map_err(|_| "Truncated PSD data".to_owned())?;
        Ok(bytes)
    }
    fn u16(&mut self) -> Result<u16, String> {
        let bytes = self.bytes(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let bytes = self.bytes(4)?;
        Ok(u32::from_be_bytes(bytes.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_be_bytes(self.bytes(8)?.try_into().unwrap()))
    }
    fn position(&mut self) -> Result<u64, String> {
        self.input
            .stream_position()
            .map_err(|error| error.to_string())
    }
    fn seek(&mut self, position: u64) -> Result<(), String> {
        if position > self.length {
            return Err("Truncated PSD section".into());
        }
        self.input
            .seek(SeekFrom::Start(position))
            .map_err(|error| error.to_string())?;
        Ok(())
    }
    fn skip_section(&mut self) -> Result<(), String> {
        let length = self.u32()? as u64;
        let position = self.position()?;
        self.seek(
            position
                .checked_add(length)
                .ok_or("PSD/PSB section overflow")?,
        )
    }
}

pub(super) fn decode<R: Read + Seek>(mut input: R) -> Result<image::RgbaImage, String> {
    decode_sized(&mut input, None)
}
fn decode_sized<R: Read + Seek>(
    mut input: R,
    target: Option<[u32; 2]>,
) -> Result<image::RgbaImage, String> {
    let length = input
        .seek(SeekFrom::End(0))
        .map_err(|error| error.to_string())?;
    input
        .seek(SeekFrom::Start(0))
        .map_err(|error| error.to_string())?;
    let mut reader = Reader { input, length };
    if reader.bytes(4)? != b"8BPS" {
        return Err("Not a PSD/PSB document".into());
    }
    let version = reader.u16()?;
    if !matches!(version, 1 | 2) {
        return Err("Unsupported Photoshop document version".into());
    }
    reader.bytes(6)?;
    let channels = reader.u16()? as usize;
    let height = reader.u32()?;
    let width = reader.u32()?;
    let depth = reader.u16()?;
    let mode = reader.u16()?;
    let axis_limit = if target.is_some() {
        if version == 2 { 300_000 } else { 30_000 }
    } else {
        8192
    };
    if width == 0
        || height == 0
        || width > axis_limit
        || height > axis_limit
        || !(1..=56).contains(&channels)
    {
        return Err(
            "PSD/PSB dimensions exceed the preview limit or channel count is invalid".into(),
        );
    }
    if depth != 8 || !matches!(mode, 1 | 3) {
        return Err("PSD/PSB preview supports 8-bit RGB or grayscale only".into());
    }
    if channels as u64 * u64::from(width) * u64::from(height) > 512 * 1024 * 1024 {
        return Err("PSD/PSB composite exceeds the 512 MiB processing limit".into());
    }
    let colors = if mode == 3 { 3 } else { 1 };
    if channels < colors {
        return Err("PSD is missing color channels".into());
    }
    reader.skip_section()?; // color mode data
    reader.skip_section()?; // image resources; ICC color management is not applied
    let layer_length = if version == 2 {
        reader.u64()?
    } else {
        reader.u32()? as u64
    };
    let layer_start = reader.position()?;
    let layer_end = layer_start
        .checked_add(layer_length)
        .filter(|end| *end <= reader.length)
        .ok_or("Truncated PSD/PSB layer section")?;
    let mut has_alpha = false;
    let length_bytes = if version == 2 { 8 } else { 4 };
    if layer_length > 0 {
        if layer_length < length_bytes {
            return Err("Truncated PSD/PSB layer info length".into());
        }
        let info_length = if version == 2 {
            reader.u64()?
        } else {
            reader.u32()? as u64
        };
        if info_length > layer_length - length_bytes {
            return Err("Invalid PSD/PSB layer section".into());
        }
        if info_length >= 2 {
            has_alpha = (reader.u16()? as i16) < 0;
        }
    }
    reader.seek(layer_end)?;
    if has_alpha && channels <= colors {
        return Err("PSD is missing merged transparency".into());
    }
    let compression = reader.u16()?;
    if compression > 3 {
        return Err("Unknown PSD composite compression".into());
    }
    let mut row_lengths = Vec::new();
    if compression == 1 {
        if channels * height as usize > 8 * 1024 * 1024 {
            return Err("PSD/PSB row table exceeds preview limit".into());
        }
        for _ in 0..channels * height as usize {
            row_lengths.push(if version == 2 {
                reader.u32()? as usize
            } else {
                reader.u16()? as usize
            });
        }
    }
    let [out_width, out_height] = if let Some([w, h]) = target {
        let factor = (w as f64 / width as f64)
            .min(h as f64 / height as f64)
            .min(1.);
        [
            ((width as f64 * factor).round() as u32).max(1),
            ((height as f64 * factor).round() as u32).max(1),
        ]
    } else {
        [width, height]
    };
    let selected_row = |y: u32| {
        let row = (u64::from(y) * u64::from(out_height)).div_ceil(u64::from(height)) as u32;
        (row < out_height
            && u64::from(row) * u64::from(height) / u64::from(out_height) == u64::from(y))
        .then_some(row)
    };
    let mut output =
        image::RgbaImage::from_pixel(out_width, out_height, image::Rgba([0, 0, 0, 255]));
    if compression >= 2 {
        let mut zip = flate2::read::ZlibDecoder::new(reader.input);
        let mut row = vec![0; width as usize];
        for channel in 0..channels {
            for y in 0..height {
                zip.read_exact(&mut row).map_err(|e| e.to_string())?;
                let Some(out_y) = selected_row(y) else {
                    continue;
                };
                if compression == 3 {
                    for x in 1..row.len() {
                        row[x] = row[x].wrapping_add(row[x - 1]);
                    }
                }
                apply_row(&mut output, &row, out_y, channel, colors, mode, has_alpha);
            }
        }
        if zip.read(&mut [0]).map_err(|e| e.to_string())? != 0 {
            return Err("Unexpected ZIP composite data".into());
        }
    } else {
        for channel in 0..channels {
            let keep = channel < colors || (has_alpha && channel == colors);
            for y in 0..height as usize {
                let count = if compression == 0 {
                    width as usize
                } else {
                    row_lengths[channel * height as usize + y]
                };
                if compression == 1 && count > width as usize * 2 + 1024 {
                    return Err("PSD/PSB RLE row exceeds preview limit".into());
                }
                if !keep || selected_row(y as u32).is_none() {
                    let position = reader.position()?;
                    reader.seek(
                        position
                            .checked_add(count as u64)
                            .ok_or("PSD/PSB row overflow")?,
                    )?;
                    continue;
                }
                let bytes = reader.bytes(count)?;
                let row = if compression == 0 {
                    bytes
                } else {
                    unpack_row(&bytes, width as usize)?
                };
                apply_row(
                    &mut output,
                    &row,
                    selected_row(y as u32).unwrap(),
                    channel,
                    colors,
                    mode,
                    has_alpha,
                );
            }
        }
    }
    // Photoshop mattes the merged RGB against white. Some other writers store
    // straight RGB, which can be recognized if a component is below the matte.
    if has_alpha
        && output
            .pixels()
            .all(|p| p.0[..3].iter().all(|v| *v >= 255 - p[3]))
    {
        for p in output.pixels_mut() {
            let a = u32::from(p[3]);
            for c in &mut p.0[..3] {
                *c = if a == 0 {
                    0
                } else {
                    ((u32::from(*c) - (255 - a)) * 255 + a / 2)
                        .div_euclid(a)
                        .min(255) as u8
                };
            }
        }
    }
    Ok(output)
}

fn apply_row(
    out: &mut image::RgbaImage,
    row: &[u8],
    y: u32,
    channel: usize,
    colors: usize,
    mode: u16,
    has_alpha: bool,
) {
    if channel >= colors && !(channel == colors && has_alpha) {
        return;
    }
    for x in 0..out.width() {
        let value = row[(u64::from(x) * row.len() as u64 / u64::from(out.width())) as usize];
        let p = out.get_pixel_mut(x, y);
        if channel == colors {
            p[3] = value;
        } else if mode == 1 {
            p.0[..3].fill(value);
        } else {
            p[channel] = value;
        }
    }
}

pub(super) fn unpack_row(bytes: &[u8], width: usize) -> Result<Vec<u8>, String> {
    let mut row = Vec::with_capacity(width);
    let mut position = 0;
    while position < bytes.len() {
        let control = bytes[position] as i8;
        position += 1;
        if control >= 0 {
            let count = control as usize + 1;
            if position + count > bytes.len() || row.len() + count > width {
                return Err("Invalid PSD RLE row".into());
            }
            row.extend_from_slice(&bytes[position..position + count]);
            position += count;
        } else if control != -128 {
            let count = (1i16 - control as i16) as usize;
            if position >= bytes.len() || row.len() + count > width {
                return Err("Invalid PSD RLE run".into());
            }
            row.resize(row.len() + count, bytes[position]);
            position += 1;
        }
    }
    if row.len() != width {
        return Err("Incomplete PSD RLE row".into());
    }
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn psb_fixture(compression: u16, data: &[u8]) -> Vec<u8> {
        let mut bytes = fixture(compression, data);
        bytes[4..6].copy_from_slice(&2u16.to_be_bytes());
        bytes.splice(34..38, 0u64.to_be_bytes());
        bytes
    }
    #[test]
    fn psb_raw_and_32_bit_rle_lengths_match_psd_pixels() {
        let raw = decode(std::io::Cursor::new(psb_fixture(
            0,
            &[255, 0, 0, 255, 10, 20],
        )))
        .unwrap();
        let mut data = Vec::new();
        for _ in 0..3 {
            data.extend(3u32.to_be_bytes());
        }
        data.extend([1, 255, 0, 1, 0, 255, 1, 10, 20]);
        let rle = decode(std::io::Cursor::new(psb_fixture(1, &data))).unwrap();
        assert_eq!(raw, rle);
        assert_eq!(raw.get_pixel(1, 0).0, [0, 255, 20, 255]);
    }
    #[test]
    fn psb_zip_prediction_and_64_bit_alpha_layer_lengths_decode() {
        use std::io::Write;
        for (compression, source) in [
            (2, vec![255, 0, 0, 255, 10, 20]),
            (3, vec![255, 1, 0, 255, 10, 10]),
        ] {
            let mut encoder =
                flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(&source).unwrap();
            let data = encoder.finish().unwrap();
            let image = decode(std::io::Cursor::new(psb_fixture(compression, &data))).unwrap();
            assert_eq!(image.get_pixel(0, 0).0, [255, 0, 10, 255]);
            assert_eq!(image.get_pixel(1, 0).0, [0, 255, 20, 255]);
        }
        let mut bytes = psb_fixture(0, &[255, 0, 0, 255, 10, 20, 128, 0]);
        bytes[12..14].copy_from_slice(&4u16.to_be_bytes());
        let mut layer = 10u64.to_be_bytes().to_vec();
        layer.extend(2u64.to_be_bytes());
        layer.extend((-1i16).to_be_bytes());
        bytes.splice(34..42, layer);
        let image = decode(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(image.get_pixel(0, 0).0, [255, 0, 10, 128]);
        assert_eq!(image.get_pixel(1, 0).0, [0, 255, 20, 0]);
    }
    #[test]
    fn bounded_psb_samples_large_composites_without_allocating_full_size() {
        let mut data = (0..10_000).map(|x| x as u8).collect::<Vec<_>>();
        data.extend(vec![20; 10_000]);
        data.extend(vec![30; 10_000]);
        let mut bytes = psb_fixture(0, &data);
        bytes[18..22].copy_from_slice(&10_000u32.to_be_bytes());
        assert!(decode(std::io::Cursor::new(&bytes)).is_err());
        let image = decode_sized(std::io::Cursor::new(bytes), Some([320, 640])).unwrap();
        assert_eq!(image.dimensions(), (320, 1));
        assert_eq!(
            image.get_pixel(319, 0).0,
            [(319 * 10_000 / 320) as u8, 20, 30, 255]
        );
        let mut bad = psb_fixture(0, &[]);
        bad[34..42].copy_from_slice(&u64::MAX.to_be_bytes());
        assert!(decode_sized(std::io::Cursor::new(bad), Some([320, 640])).is_err());
    }
    fn fixture(compression: u16, data: &[u8]) -> Vec<u8> {
        let mut bytes = b"8BPS\0\x01\0\0\0\0\0\0\0\x03".to_vec();
        bytes.extend(1u32.to_be_bytes());
        bytes.extend(2u32.to_be_bytes());
        bytes.extend(8u16.to_be_bytes());
        bytes.extend(3u16.to_be_bytes());
        for _ in 0..3 {
            bytes.extend(0u32.to_be_bytes());
        }
        bytes.extend(compression.to_be_bytes());
        bytes.extend(data);
        bytes
    }
    #[test]
    fn raw_rgb_and_rle_composite_decode() {
        let raw = decode(std::io::Cursor::new(fixture(0, &[255, 0, 0, 255, 10, 20]))).unwrap();
        assert_eq!(raw.get_pixel(0, 0).0, [255, 0, 10, 255]);
        let rle = decode(std::io::Cursor::new(fixture(
            1,
            &[0, 3, 0, 3, 0, 3, 1, 255, 0, 1, 0, 255, 1, 10, 20],
        )))
        .unwrap();
        assert_eq!(raw, rle);
    }
    #[test]
    fn malformed_runs_and_missing_composite_are_rejected() {
        assert!(unpack_row(&[127, 1], 2).is_err());
        assert!(unpack_row(&[254, 1], 2).is_err());
        assert!(decode(std::io::Cursor::new(fixture(0, &[1]))).is_err());
        assert!(decode(std::io::Cursor::new(fixture(2, &[]))).is_err());
    }

    #[test]
    fn merged_transparency_and_unsupported_depth() {
        let mut bytes = fixture(0, &[255, 0, 0, 255, 10, 20, 128, 0]);
        bytes[12..14].copy_from_slice(&4u16.to_be_bytes());
        bytes.splice(34..38, [0, 0, 0, 6, 0, 0, 0, 2, 255, 255]);
        let image = decode(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(image.get_pixel(0, 0).0, [255, 0, 10, 128]);
        assert_eq!(image.get_pixel(1, 0).0, [0, 255, 20, 0]);
        let mut bytes = fixture(0, &[]);
        bytes[22..24].copy_from_slice(&16u16.to_be_bytes());
        assert!(decode(std::io::Cursor::new(bytes)).is_err());
    }
}
