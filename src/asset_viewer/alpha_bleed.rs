use image::RgbaImage;

fn neighbors(index: usize, width: usize, height: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (index % width, index / width);
    (y.saturating_sub(1)..=(y + 1).min(height - 1))
        .flat_map(move |row| {
            (x.saturating_sub(1)..=(x + 1).min(width - 1)).map(move |col| row * width + col)
        })
        .filter(move |&other| other != index)
}

/// Match AlphaBleed's synchronous eight-neighbor averages and ties-to-even rounding.
/// Only the current boundary is visited after the initial scan.
pub(super) fn apply(sheet: &mut RgbaImage) {
    let width = sheet.width() as usize;
    fill(sheet.as_mut(), width, 4);
}

/// Color (one or three samples) followed by alpha, at the source precision.
pub(super) fn fill<T>(pixels: &mut [T], width: usize, channels: usize) -> bool
where
    T: Copy + Into<u32> + TryFrom<u32>,
{
    let alpha = channels - 1;
    let mut samples = pixels.chunks_exact(channels);
    if width == 0
        || !samples.clone().any(|p| p[alpha].into() > 0)
        || !samples.any(|p| p[alpha].into() == 0)
    {
        return false;
    }
    let height = pixels.len() / channels / width;
    const EMPTY: u8 = 0;
    const QUEUED: u8 = 1;
    const FILLED: u8 = 2;
    let mut state: Vec<_> = pixels
        .chunks_exact(channels)
        .map(|p| if p[alpha].into() == 0 { EMPTY } else { FILLED })
        .collect();
    let mut current = Vec::new();
    let mut next = Vec::new();
    for index in 0..state.len() {
        if state[index] == EMPTY && neighbors(index, width, height).any(|j| state[j] == FILLED) {
            state[index] = QUEUED;
            current.push(index as u32);
        }
    }
    let mut changed = false;
    while !current.is_empty() {
        for &index in &current {
            let mut sums = [0u32; 3];
            let mut count = 0u32;
            for j in neighbors(index as usize, width, height) {
                match state[j] {
                    FILLED => {
                        for (channel, sum) in sums[..alpha].iter_mut().enumerate() {
                            *sum += pixels[channels * j + channel].into();
                        }
                        count += 1;
                    }
                    EMPTY => {
                        state[j] = QUEUED;
                        next.push(j as u32);
                    }
                    _ => {}
                }
            }
            debug_assert!(count > 0);
            let offset = channels * index as usize;
            for (channel, &sum) in sums[..alpha].iter().enumerate() {
                let mean = (sum as f64 / count as f64).round_ties_even() as u32;
                changed |= pixels[offset + channel].into() != mean;
                pixels[offset + channel] = T::try_from(mean).ok().expect("mean fits source sample");
            }
        }
        // Pixels from this pass become donors together, independent of traversal order.
        for index in current.drain(..) {
            state[index as usize] = FILLED;
        }
        std::mem::swap(&mut current, &mut next);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn a_single_faint_pixel_reaches_beyond_512_passes() {
        let mut sheet = RgbaImage::new(1, 1024);
        sheet[(0, 0)] = Rgba([11, 17, 93, 1]);
        apply(&mut sheet);
        assert_eq!(sheet[(0, 0)].0, [11, 17, 93, 1]);
        assert!(sheet.pixels().skip(1).all(|p| p.0 == [11, 17, 93, 0]));
    }

    #[test]
    fn synchronous_passes_match_alpha_bleed_reference() {
        let mut sheet = RgbaImage::from_pixel(5, 4, Rgba([70, 80, 90, 0]));
        let blank = sheet.clone();
        apply(&mut sheet);
        assert_eq!(sheet, blank);
        sheet[(0, 0)] = Rgba([0, 1, 0, 1]);
        sheet[(2, 0)] = Rgba([1, 2, 255, 128]);
        sheet[(4, 2)] = Rgba([91, 20, 3, 255]);
        let original = sheet.clone();
        apply(&mut sheet);
        for (x, y, before) in original.enumerate_pixels() {
            assert_eq!(before[3], sheet[(x, y)][3]);
            if before[3] > 0 {
                assert_eq!(*before, sheet[(x, y)]);
            }
        }
        // First pass tests 0.5, 1.5 and 127.5; lower corners require multiple passes.
        for (x, y, rgb) in [
            (1, 0, [0, 2, 128]),
            (1, 1, [0, 2, 128]),
            (3, 1, [46, 11, 129]),
            (0, 3, [0, 2, 96]),
            (1, 3, [34, 9, 75]),
            (4, 3, [91, 20, 3]),
        ] {
            assert_eq!(sheet[(x, y)].0[..3], rgb);
        }
    }
}
