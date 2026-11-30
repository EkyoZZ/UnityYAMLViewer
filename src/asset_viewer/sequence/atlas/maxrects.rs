use super::{Algorithm, Options, Rect};

impl Rect {
    fn right(self) -> u32 {
        self.x + self.w
    }
    fn bottom(self) -> u32 {
        self.y + self.h
    }
    fn contains(self, other: Self) -> bool {
        self.x <= other.x
            && self.y <= other.y
            && self.right() >= other.right()
            && self.bottom() >= other.bottom()
    }
}

fn score(r: Rect, width: u32, height: u32, algorithm: Algorithm) -> (u32, u32, u32, u32) {
    let (dw, dh) = (r.w - width, r.h - height);
    let short = dw.min(dh);
    match algorithm {
        Algorithm::Area => (r.w * r.h - width * height, short, r.y, r.x),
        Algorithm::BottomLeft => (r.y + height, r.x, short, dw.max(dh)),
        _ => (short, dw.max(dh), r.y, r.x),
    }
}

fn occupy(free: &mut Vec<Rect>, used: Rect) {
    let mut split = Vec::new();
    free.retain(|&r| {
        if used.x >= r.right()
            || used.right() <= r.x
            || used.y >= r.bottom()
            || used.bottom() <= r.y
        {
            return true;
        }
        if used.x > r.x {
            split.push(Rect {
                w: used.x - r.x,
                ..r
            });
        }
        if used.y > r.y {
            split.push(Rect {
                h: used.y - r.y,
                ..r
            });
        }
        if used.right() < r.right() {
            split.push(Rect {
                x: used.right(),
                w: r.right() - used.right(),
                ..r
            });
        }
        if used.bottom() < r.bottom() {
            split.push(Rect {
                y: used.bottom(),
                h: r.bottom() - used.bottom(),
                ..r
            });
        }
        false
    });
    for r in split {
        if free.iter().any(|f| f.contains(r)) {
            continue;
        }
        free.retain(|&f| !r.contains(f));
        free.push(r);
    }
}

pub(super) fn pack(
    sizes: &[(u32, u32)],
    order: &[usize],
    width: u32,
    options: Options,
    algorithm: Algorithm,
) -> Option<((u32, u32), Vec<(u32, u32)>)> {
    let gap = options.spacing;
    let mut free = vec![Rect {
        x: 0,
        y: 0,
        w: width + gap,
        h: options.max_height + gap,
    }];
    let mut positions = vec![(0, 0); sizes.len()];
    let (mut w, mut h) = (0, 0);
    for &i in order {
        let (sw, sh) = sizes[i];
        let slot = free
            .iter()
            .copied()
            .filter(|r| r.w >= sw + gap && r.h >= sh + gap)
            .min_by_key(|&r| score(r, sw + gap, sh + gap, algorithm))?;
        positions[i] = (slot.x, slot.y);
        w = w.max(slot.x + sw);
        h = h.max(slot.y + sh);
        occupy(
            &mut free,
            Rect {
                x: slot.x,
                y: slot.y,
                w: sw + gap,
                h: sh + gap,
            },
        );
    }
    let size = options.output_size(w, h)?;
    if algorithm == Algorithm::BottomLeft {
        // The packing coordinates for this heuristic grow up from the lower edge.
        for (point, &(_, height)) in positions.iter_mut().zip(sizes) {
            point.1 = size.1 - point.1 - height;
        }
    }
    Some((size, positions))
}
