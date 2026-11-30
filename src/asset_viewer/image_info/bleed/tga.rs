use super::{Info, alpha_bleed};

const FOOTER: &[u8] = b"TRUEVISION-XFILE.\0";

fn offset(data: &[u8], pos: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(pos..pos + 4)?.try_into().ok()?) as usize)
}

pub(in crate::asset_viewer::image_info) fn has_alpha(data: &[u8]) -> bool {
    let Some(h) = data.get(..18) else {
        return false;
    };
    let declared = h[17] & 15;
    let alpha_bits = match (h[2], h[16]) {
        (2 | 10, 32) | (3 | 11, 16) => 8,
        (2 | 10, 16) => 1,
        _ => return false,
    };
    if data.len() >= 26
        && data.ends_with(FOOTER)
        && let Some(ext) = offset(data, data.len() - 26).filter(|&x| x != 0)
    {
        return matches!(data.get(ext + 494), Some(3 | 4))
            && (declared == 0 || declared == alpha_bits);
    }
    declared == alpha_bits
}

fn take<'a>(bytes: &mut &'a [u8], len: usize) -> Result<&'a [u8], String> {
    let (data, rest) = bytes
        .split_at_checked(len)
        .ok_or("Truncated TGA image data")?;
    *bytes = rest;
    Ok(data)
}

pub(super) fn process(info: &Info) -> Result<Option<Vec<u8>>, String> {
    let data = info.bytes.as_slice();
    let width = info.width as usize;
    let height = info.height as usize;
    let stride = usize::from(data[16]) / 8;
    let rle = matches!(data[2], 10 | 11);
    let word = |i| usize::from(u16::from_le_bytes([data[i], data[i + 1]]));
    let map_bytes = if data[1] == 1 {
        word(5) * usize::from(data[7]).div_ceil(8)
    } else {
        0
    };
    let start = 18 + usize::from(data[0]) + map_bytes;
    let mut rest = data.get(start..).ok_or("Invalid TGA image start")?;
    let len = width * height * stride;
    let mut pixels = Vec::with_capacity(len);
    if rle {
        while pixels.len() < len {
            let packet = take(&mut rest, 1)?[0];
            let count = usize::from(packet & 127) + 1;
            if count * stride > len - pixels.len() {
                return Err("Invalid TGA packet length".into());
            }
            if packet < 128 {
                pixels.extend_from_slice(take(&mut rest, count * stride)?);
            } else {
                let pixel = take(&mut rest, stride)?;
                for _ in 0..count {
                    pixels.extend_from_slice(pixel);
                }
            }
        }
    } else {
        pixels.extend_from_slice(take(&mut rest, len)?);
    }
    // Eight-neighbor averaging is invariant under the horizontal/vertical origin flips.
    if matches!(data[2], 2 | 10) && stride == 2 {
        let mut samples = Vec::with_capacity(width * height * 4);
        for pair in pixels.chunks_exact(2) {
            let p = u16::from_le_bytes([pair[0], pair[1]]);
            samples.extend([
                (p & 31) as u8,
                ((p >> 5) & 31) as u8,
                ((p >> 10) & 31) as u8,
                (p >> 15) as u8,
            ]);
        }
        if !alpha_bleed::fill(&mut samples, width, 4) {
            return Ok(None);
        }
        for (dest, p) in pixels.chunks_exact_mut(2).zip(samples.chunks_exact(4)) {
            let packed = u16::from(p[0])
                | u16::from(p[1]) << 5
                | u16::from(p[2]) << 10
                | u16::from(p[3]) << 15;
            dest.copy_from_slice(&packed.to_le_bytes());
        }
    } else if !alpha_bleed::fill(&mut pixels, width, stride) {
        return Ok(None);
    }
    if !rle {
        let mut out = data.to_vec();
        out[start..start + len].copy_from_slice(&pixels);
        return Ok(Some(out));
    }
    let mut out = data[..start].to_vec();
    let mut rows = Vec::with_capacity(height);
    for row in pixels.chunks_exact(width * stride) {
        rows.push(out.len());
        encode_row(&mut out, row, stride);
    }
    let old_end = data.len() - rest.len();
    let new_end = out.len();
    out.extend_from_slice(rest);
    if rest.len() >= 26 && rest.ends_with(FOOTER) {
        relocate_metadata(&mut out, old_end, new_end, &rows)?;
    }
    Ok(Some(out))
}

// TGA packets contain up to 128 pixels and may not cross rows with scan-line tables.
fn encode_row(out: &mut Vec<u8>, mut row: &[u8], stride: usize) {
    while !row.is_empty() {
        let first = &row[..stride];
        let run = row
            .chunks_exact(stride)
            .take(128)
            .take_while(|&p| p == first)
            .count();
        if run > 1 {
            out.push(0x80 | (run - 1) as u8);
            out.extend_from_slice(first);
            row = &row[run * stride..];
        } else {
            let mut count = 1;
            while count < (row.len() / stride).min(128) {
                let i = count * stride;
                if row.get(i + stride..i + stride * 2) == Some(&row[i..i + stride]) {
                    break;
                }
                count += 1;
            }
            out.push((count - 1) as u8);
            out.extend_from_slice(&row[..count * stride]);
            row = &row[count * stride..];
        }
    }
}

fn relocate_metadata(
    out: &mut [u8],
    old_end: usize,
    new_end: usize,
    rows: &[usize],
) -> Result<(), String> {
    let footer = out.len() - 26;
    let relocate = |bytes: &mut [u8], pos: usize| -> Result<usize, String> {
        let old = offset(bytes, pos).ok_or("Invalid TGA metadata pointer")?;
        if old == 0 {
            return Ok(0);
        }
        let new = old
            .checked_sub(old_end)
            .and_then(|n| n.checked_add(new_end))
            .filter(|&n| n < footer)
            .ok_or("Invalid TGA metadata offset")?;
        bytes[pos..pos + 4].copy_from_slice(&(new as u32).to_le_bytes());
        Ok(new)
    };
    let ext = relocate(out, footer)?;
    if ext != 0 {
        if ext + 495 > footer {
            return Err("Truncated TGA extension".into());
        }
        relocate(out, ext + 482)?; // color correction table
        relocate(out, ext + 486)?; // postage stamp
        let table = relocate(out, ext + 490)?;
        if table != 0 {
            let entries = out[..footer]
                .get_mut(table..table + rows.len() * 4)
                .ok_or("Truncated TGA scan-line table")?;
            for (entry, &row) in entries.chunks_exact_mut(4).zip(rows) {
                entry.copy_from_slice(&(row as u32).to_le_bytes());
            }
        }
    }
    let dir = relocate(out, footer + 4)?;
    if dir != 0 {
        let count = out[..footer]
            .get(dir..dir + 2)
            .ok_or("Invalid TGA developer directory")?;
        let count = usize::from(u16::from_le_bytes([count[0], count[1]]));
        if dir + 2 + count * 10 > footer {
            return Err("Truncated TGA developer directory".into());
        }
        for i in 0..count {
            relocate(out, dir + 4 + 10 * i)?;
        }
    }
    Ok(())
}
