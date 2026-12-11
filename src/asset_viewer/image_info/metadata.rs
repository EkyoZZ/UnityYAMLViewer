//! Clear allowlisted descriptions in place. Never re-encode pixels or relocate data.
use std::{collections::HashSet, ops::Range};
fn range(start: usize, len: usize, total: usize) -> Result<Range<usize>, String> {
    let end = start
        .checked_add(len)
        .filter(|end| *end <= total)
        .ok_or("Metadata range outside file")?;
    Ok(start..end)
}
fn overlap(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}
fn le16(b: &[u8], p: usize) -> Result<usize, String> {
    Ok(u16::from_le_bytes(
        b.get(range(p, 2, b.len())?)
            .ok_or("Invalid word")?
            .try_into()
            .unwrap(),
    ) as usize)
}
fn le32(b: &[u8], p: usize) -> Result<usize, String> {
    Ok(u32::from_le_bytes(
        b.get(range(p, 4, b.len())?)
            .ok_or("Invalid offset")?
            .try_into()
            .unwrap(),
    ) as usize)
}
fn clear_ranges(
    bytes: &[u8],
    clear: &[Range<usize>],
    protected: &[Range<usize>],
) -> Result<Vec<u8>, String> {
    if clear
        .iter()
        .any(|a| protected.iter().any(|b| overlap(a, b)))
    {
        return Err("Description overlaps protected image or unknown metadata".into());
    }
    let mut out = bytes.to_vec();
    for r in clear {
        out[r.clone()].fill(0);
    }
    Ok(out)
}
pub(super) fn tga(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 18 {
        return Err("Truncated TGA header".into());
    }
    // Legacy files, Image ID and undocumented trailers are deliberately untouched.
    if bytes.len() < 26 || !bytes.ends_with(b"TRUEVISION-XFILE.\0") {
        return Ok(bytes.to_vec());
    }
    let footer = bytes.len() - 26;
    let ext = le32(bytes, footer)?;
    if ext == 0 {
        return Ok(bytes.to_vec());
    }
    let size = le16(bytes, ext)?;
    if size < 495 {
        return Err("Unsupported TGA extension layout".into());
    }
    let extension = range(ext, size, footer)?;
    let width = le16(bytes, 12)?;
    let height = le16(bytes, 14)?;
    let pixels = width
        .checked_mul(height)
        .filter(|n| *n > 0)
        .ok_or("Invalid TGA dimensions")?;
    if !matches!(bytes[1], 0 | 1)
        || !matches!(bytes[2], 1 | 2 | 3 | 9 | 10 | 11)
        || !matches!(bytes[16], 8 | 15 | 16 | 24 | 32)
    {
        return Err("Unsupported TGA image layout".into());
    }
    let stride = (bytes[16] as usize).div_ceil(8);
    let palette = if bytes[1] == 1 {
        le16(bytes, 5)? * (bytes[7] as usize).div_ceil(8)
    } else {
        0
    };
    let mut cursor = 18 + bytes[0] as usize + palette;
    range(0, cursor, footer)?;
    if matches!(bytes[2], 9 | 10 | 11) {
        let mut remaining = pixels;
        while remaining > 0 {
            let packet = *bytes.get(cursor).ok_or("Truncated TGA packet")?;
            cursor += 1;
            let count = (packet as usize & 127) + 1;
            if count > remaining {
                return Err("Invalid TGA packet length".into());
            }
            let stored = if packet & 128 != 0 {
                stride
            } else {
                count * stride
            };
            cursor = range(cursor, stored, footer)?.end;
            remaining -= count;
        }
    } else {
        cursor = range(
            cursor,
            pixels.checked_mul(stride).ok_or("TGA size overflow")?,
            footer,
        )?
        .end;
    }
    if extension.start < cursor {
        return Err("TGA extension overlaps image data".into());
    }
    let clear = range(ext + 2, 468, footer)?; // author, comments, dates, job and software; ends before key color
    let mut protected = vec![0..cursor, footer..bytes.len(), ext + 470..extension.end];
    for (field, len) in [(482, 2048), (490, height * 4)] {
        let pointer = le32(bytes, ext + field)?;
        if pointer != 0 {
            protected.push(range(pointer, len, footer)?);
        }
    }
    let postage = le32(bytes, ext + 486)?;
    if postage != 0 {
        let h = range(postage, 2, footer)?;
        let len = 2 + bytes[h.start] as usize * bytes[h.start + 1] as usize * stride;
        protected.push(range(postage, len, footer)?);
    }
    let developer = le32(bytes, footer + 4)?;
    if developer != 0 {
        let count = le16(bytes, developer)?;
        protected.push(range(developer, 2 + count * 10, footer)?);
        for index in 0..count {
            let entry = developer + 2 + index * 10;
            protected.push(range(
                le32(bytes, entry + 2)?,
                le32(bytes, entry + 6)?,
                footer,
            )?);
        }
    }
    clear_ranges(bytes, &[clear], &protected)
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Main,
    Exif,
    Gps,
    Other,
}
struct Tiff<'a> {
    bytes: &'a [u8],
    little: bool,
}
impl Tiff<'_> {
    fn u16(&self, p: usize) -> Result<usize, String> {
        let b: &[u8; 2] = self
            .bytes
            .get(range(p, 2, self.bytes.len())?)
            .unwrap()
            .try_into()
            .unwrap();
        Ok(if self.little {
            u16::from_le_bytes(*b)
        } else {
            u16::from_be_bytes(*b)
        } as usize)
    }
    fn u32(&self, p: usize) -> Result<usize, String> {
        let b: &[u8; 4] = self
            .bytes
            .get(range(p, 4, self.bytes.len())?)
            .unwrap()
            .try_into()
            .unwrap();
        Ok(if self.little {
            u32::from_le_bytes(*b)
        } else {
            u32::from_be_bytes(*b)
        } as usize)
    }
}
fn exif(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 8 {
        return Err("Truncated EXIF TIFF header".into());
    }
    let little = match &bytes[..2] {
        b"II" => true,
        b"MM" => false,
        _ => return Err("Unknown EXIF byte order".into()),
    };
    let t = Tiff { bytes, little };
    if t.u16(2)? != 42 {
        return Err("Unsupported EXIF TIFF header".into());
    }
    let mut queue = vec![(t.u32(4)?, Kind::Main)];
    let mut visited = HashSet::new();
    let mut clear = Vec::new();
    let mut protected = vec![0..8];
    let mut entries = 0;
    while let Some((offset, kind)) = queue.pop() {
        if offset == 0 {
            continue;
        }
        if !visited.insert(offset) || visited.len() > 64 {
            return Err("Cyclic or excessive EXIF directories".into());
        }
        let count = t.u16(offset)?;
        entries += count;
        if entries > 4096 {
            return Err("Too many EXIF entries".into());
        }
        let table = range(offset, 2 + count * 12 + 4, bytes.len())?;
        protected.push(offset..offset + 2);
        protected.push(table.end - 4..table.end);
        queue.push((t.u32(table.end - 4)?, kind));
        let mut jpeg_offset = None;
        let mut jpeg_length = None;
        let mut strips = None;
        let mut strip_lengths = None;
        for index in 0..count {
            let entry = offset + 2 + index * 12;
            let tag = t.u16(entry)?;
            let typ = t.u16(entry + 2)?;
            let n = t.u32(entry + 4)?;
            let unit = match typ {
                1 | 2 | 6 | 7 => 1,
                3 | 8 => 2,
                4 | 9 | 11 | 13 => 4,
                5 | 10 | 12 => 8,
                _ => return Err("Unknown EXIF field type; preserving file".into()),
            };
            let len = n.checked_mul(unit).ok_or("EXIF field size overflow")?;
            let value = if len <= 4 {
                range(entry + 8, len, bytes.len())?
            } else {
                range(t.u32(entry + 8)?, len, bytes.len())?
            };
            let description = match kind {
                Kind::Main => {
                    (matches!(tag, 0x010e | 0x0131 | 0x0132 | 0x013b) && typ == 2)
                        || (matches!(tag, 0x9c9b | 0x9c9c | 0x9c9d | 0x9c9f)
                            && typ == 1
                            && len % 2 == 0)
                }
                Kind::Exif => {
                    (matches!(tag,0x9003|0x9004|0x9010..=0x9012|0x9290..=0x9292|0xa430)
                        && typ == 2)
                        || (tag == 0x9286 && typ == 7)
                }
                _ => false,
            };
            protected.push(entry..entry + 8);
            if len > 4 {
                protected.push(entry + 8..entry + 12);
            } else if len < 4 {
                protected.push(entry + 8 + len..entry + 12);
            }
            if description {
                clear.push(value.clone());
            } else {
                protected.push(value.clone());
            }
            if matches!(tag, 0x8769 | 0x8825 | 0xa005 | 0x014a) {
                if !matches!(typ, 4 | 13) || n > 64 {
                    return Err("Invalid EXIF directory pointer".into());
                }
                let next_kind = match tag {
                    0x8769 => Kind::Exif,
                    0x8825 => Kind::Gps,
                    _ => Kind::Other,
                };
                for i in 0..n {
                    queue.push((t.u32(value.start + i * 4)?, next_kind));
                }
            }
            if matches!(tag, 0x0201 | 0x0202 | 0x0111 | 0x0117) {
                if !matches!(typ, 3 | 4) || n > 4096 {
                    return Err("Invalid EXIF thumbnail pointer".into());
                }
                let values = (0..n)
                    .map(|i| {
                        if typ == 3 {
                            t.u16(value.start + i * 2)
                        } else {
                            t.u32(value.start + i * 4)
                        }
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                match tag {
                    0x0201 => jpeg_offset = Some(values),
                    0x0202 => jpeg_length = Some(values),
                    0x0111 => strips = Some(values),
                    _ => strip_lengths = Some(values),
                }
            }
        }
        for (offsets, lengths) in [(jpeg_offset, jpeg_length), (strips, strip_lengths)] {
            match (offsets, lengths) {
                (None, None) => (),
                (Some(offsets), Some(lengths)) if offsets.len() == lengths.len() => {
                    for (offset, len) in offsets.into_iter().zip(lengths) {
                        protected.push(range(offset, len, bytes.len())?);
                    }
                }
                _ => return Err("Incomplete EXIF thumbnail references".into()),
            }
        }
    }
    clear_ranges(bytes, &clear, &protected)
}
pub(super) fn jpeg(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if !bytes.starts_with(&[0xff, 0xd8]) {
        return Err("Not JPEG".into());
    }
    let mut out = bytes.to_vec();
    let mut cursor = 2;
    let mut entropy = false;
    let mut ended = false;
    while cursor < bytes.len() {
        if entropy {
            while cursor < bytes.len() && bytes[cursor] != 0xff {
                cursor += 1;
            }
            if cursor >= bytes.len() {
                break;
            }
            let mut p = cursor + 1;
            while bytes.get(p) == Some(&0xff) {
                p += 1;
            }
            let marker = *bytes.get(p).ok_or("Truncated JPEG entropy marker")?;
            if marker == 0 || matches!(marker, 0xd0..=0xd7) {
                cursor = p + 1;
                continue;
            }
            entropy = false;
        }
        if bytes.get(cursor) != Some(&0xff) {
            return Err("Invalid JPEG marker".into());
        }
        while bytes.get(cursor) == Some(&0xff) {
            cursor += 1;
        }
        let marker = *bytes.get(cursor).ok_or("Truncated JPEG marker")?;
        cursor += 1;
        if marker == 0xd9 {
            ended = true;
            break;
        }
        if marker == 0x01 || matches!(marker, 0xd0..=0xd7) {
            continue;
        }
        if marker == 0 || marker == 0xd8 {
            return Err("Invalid JPEG marker sequence".into());
        }
        let length = u16::from_be_bytes(
            bytes
                .get(range(cursor, 2, bytes.len())?)
                .unwrap()
                .try_into()
                .unwrap(),
        ) as usize;
        if length < 2 {
            return Err("Invalid JPEG segment length".into());
        }
        let segment = range(cursor, length, bytes.len())?;
        let data = cursor + 2;
        if marker == 0xfe {
            out[data..segment.end].fill(0);
        } else if marker == 0xe1 && bytes[data..segment.end].starts_with(b"Exif\0\0") {
            let start = data + 6;
            let cleaned = exif(&bytes[start..segment.end])?;
            out[start..segment.end].copy_from_slice(&cleaned);
        }
        cursor = segment.end;
        if marker == 0xda {
            entropy = true;
        }
    }
    if !ended {
        return Err("JPEG end marker missing".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tga_sample() -> (Vec<u8>, usize) {
        let mut b = vec![0u8; 18];
        b[2] = 2;
        b[12] = 1;
        b[14] = 1;
        b[16] = 24;
        b[17] = 32;
        b.extend([3, 2, 1]);
        b.extend(b"unknown trailer");
        let ext = b.len();
        let mut area = vec![0; 495];
        area[..2].copy_from_slice(&495u16.to_le_bytes());
        area[2..470].fill(b'x');
        area[470..482].copy_from_slice(&[7, 6, 5, 4, 1, 0, 1, 0, 22, 0, 10, 0]);
        area[494] = 3;
        b.extend(area);
        b.extend((ext as u32).to_le_bytes());
        b.extend(0u32.to_le_bytes());
        b.extend(b"TRUEVISION-XFILE.\0");
        (b, ext)
    }
    #[test]
    fn tga_only_clears_allowlisted_fields_and_preserves_decoded_pixels() {
        let (before, ext) = tga_sample();
        let after = tga(&before).unwrap();
        assert_eq!(before.len(), after.len());
        assert!(after[ext + 2..ext + 470].iter().all(|b| *b == 0));
        for i in 0..before.len() {
            if !(ext + 2..ext + 470).contains(&i) {
                assert_eq!(before[i], after[i], "byte {i}");
            }
        }
        let decode = |b: &[u8]| {
            image::load_from_memory_with_format(b, image::ImageFormat::Tga)
                .unwrap()
                .to_rgba8()
        };
        assert_eq!(decode(&before), decode(&after));
        assert_eq!(tga(&after).unwrap(), after);
    }
    #[test]
    fn tga_rejects_metadata_pointer_aliases_into_descriptions() {
        let (mut b, ext) = tga_sample();
        b[ext + 490..ext + 494].copy_from_slice(&((ext + 20) as u32).to_le_bytes());
        assert!(tga(&b).is_err());
    }
    fn word(out: &mut Vec<u8>, value: u16, little: bool) {
        out.extend(if little {
            value.to_le_bytes()
        } else {
            value.to_be_bytes()
        });
    }
    fn long(out: &mut Vec<u8>, value: u32, little: bool) {
        out.extend(if little {
            value.to_le_bytes()
        } else {
            value.to_be_bytes()
        });
    }
    fn tiff(little: bool) -> Vec<u8> {
        let mut b = if little {
            b"II".to_vec()
        } else {
            b"MM".to_vec()
        };
        word(&mut b, 42, little);
        long(&mut b, 8, little);
        word(&mut b, 4, little);
        for (tag, typ, n, value) in [
            (0x13b, 2, 8, 62),
            (0x131, 2, 4, 0),
            (0x112, 3, 1, 6),
            (0x927c, 7, 8, 70),
        ] {
            word(&mut b, tag, little);
            word(&mut b, typ, little);
            long(&mut b, n, little);
            if tag == 0x131 {
                b.extend(b"app\0");
            } else if tag == 0x112 {
                word(&mut b, value as u16, little);
                word(&mut b, 0, little);
            } else {
                long(&mut b, value, little);
            }
        }
        long(&mut b, 0, little);
        b.extend(b"author!\0");
        b.extend(b"UNKNOWN!");
        b
    }
    fn segment(out: &mut Vec<u8>, marker: u8, data: &[u8]) {
        out.extend([255, marker]);
        out.extend(((data.len() + 2) as u16).to_be_bytes());
        out.extend(data);
    }
    #[test]
    fn jpeg_clears_com_and_exif_but_keeps_orientation_unknown_data_and_pixels() {
        for little in [true, false] {
            let source = tiff(little);
            let cleaned = exif(&source).unwrap();
            for i in 0..source.len() {
                if (62..70).contains(&i) || (30..34).contains(&i) {
                    assert_eq!(cleaned[i], 0);
                } else {
                    assert_eq!(cleaned[i], source[i], "TIFF byte {i}");
                }
            }
            let mut encoded = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut encoded, 90)
                .encode(&[12, 34, 56], 1, 1, image::ExtendedColorType::Rgb8)
                .unwrap();
            let mut before = vec![255, 216];
            let mut payload = b"Exif\0\0".to_vec();
            payload.extend(source);
            segment(&mut before, 0xe1, &payload);
            segment(&mut before, 0xfe, b"private comment");
            segment(&mut before, 0xe2, b"unknown APP2");
            before.extend(&encoded[2..]);
            let after = jpeg(&before).unwrap();
            assert_eq!(before.len(), after.len());
            assert!(after.windows(12).any(|b| b == b"unknown APP2"));
            let decode = |b: &[u8]| {
                image::load_from_memory_with_format(b, image::ImageFormat::Jpeg)
                    .unwrap()
                    .to_rgba8()
            };
            assert_eq!(decode(&before), decode(&after));
            assert_eq!(jpeg(&after).unwrap(), after);
        }
    }
    #[test]
    fn exif_aliases_cycles_and_truncated_jpeg_fail_closed() {
        let mut b = tiff(true);
        b[54..58].copy_from_slice(&62u32.to_le_bytes());
        assert!(exif(&b).is_err());
        let mut b = tiff(true);
        b[58..62].copy_from_slice(&8u32.to_le_bytes());
        assert!(exif(&b).is_err());
        assert!(jpeg(&[255, 216, 255, 254, 0, 10, 1]).is_err());
    }
}
