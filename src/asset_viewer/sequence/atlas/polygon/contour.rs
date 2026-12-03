use super::{Point, cross, twice_area};
use crate::asset_viewer::sequence::atlas::Rect;
use image::RgbaImage;

// Every occupied cell covers its complete pixel square. Coarser levels pool by
// union, so choosing a simpler boundary can only add transparent space.
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u8>,
}

impl Grid {
    fn occupied(&self, x: i32, y: i32) -> bool {
        (x as usize) < self.width
            && (y as usize) < self.height
            && self.cells[y as usize * self.width + x as usize] != 0
    }

    fn coarsen(&self) -> Self {
        let width = self.width.div_ceil(2);
        let height = self.height.div_ceil(2);
        let mut cells = vec![0; width * height];
        for (y, row) in self.cells.chunks_exact(self.width).enumerate() {
            for (x, pair) in row.chunks(2).enumerate() {
                cells[y / 2 * width + x] |= pair.iter().copied().max().unwrap();
            }
        }
        Self {
            width,
            height,
            cells,
        }
    }

    // Bilinear filtering also samples just outside a visible texel. Fit sloped
    // faces around a one-texel rim, clipped to the original sprite rectangle.
    fn with_filter_margin(&self, origin: Point, crop: Rect) -> (Self, Point) {
        let left = origin[0].saturating_sub(1);
        let top = origin[1].saturating_sub(1);
        let width = ((origin[0] + self.width as u32 + 1).min(crop.w) - left) as usize;
        let height = ((origin[1] + self.height as u32 + 1).min(crop.h) - top) as usize;
        let dx = (origin[0] - left) as usize;
        let dy = (origin[1] - top) as usize;
        let mut cells = vec![0; width * height];
        let mut band = vec![0u8; width];
        for (y, row) in self.cells.chunks_exact(self.width).enumerate() {
            band.fill(0);
            for (x, &cell) in row.iter().enumerate() {
                if cell != 0 {
                    let x = dx + x;
                    band[x.saturating_sub(1)..(x + 2).min(width)].fill(1);
                }
            }
            let y = dy + y;
            for dst in cells[y.saturating_sub(1) * width..(y + 2).min(height) * width]
                .chunks_exact_mut(width)
            {
                for (dst, &src) in dst.iter_mut().zip(&band) {
                    *dst |= src;
                }
            }
        }
        (
            Self {
                width,
                height,
                cells,
            },
            [left, top],
        )
    }

    // Walk the exterior with occupied cells on our right. A diagonal contact at
    // the boundary would make a self-touching ring, so try the next coarser grid.
    fn exterior(&self, max_corners: usize) -> Option<Vec<Point>> {
        let first = self.cells.iter().position(|&cell| cell != 0)?;
        let start = [(first % self.width) as i32, (first / self.width) as i32];
        let [mut x, mut y] = start;
        let (mut dx, mut dy) = (1, 0);
        let mut corners = vec![start.map(|n| n as u32)];
        loop {
            x += dx;
            y += dy;
            if [x, y] == start {
                return Some(corners);
            }
            // The two cells on either side of the forward edge.
            let rx = x + (dx - dy - 1) / 2;
            let ry = y + (dy + dx - 1) / 2;
            match (self.occupied(rx, ry), self.occupied(rx + dy, ry - dx)) {
                (true, false) => continue,
                (false, false) => (dx, dy) = (-dy, dx),
                (true, true) => (dx, dy) = (dy, -dx),
                (false, true) => return None,
            }
            if corners.len() >= max_corners {
                return None;
            }
            corners.push([x as u32, y as u32]);
        }
    }

    // The first boundary may belong to just one of several islands. Accept it
    // only if every cell outside it is empty. Enclosed holes stay reserved.
    fn covers_all(&self, ring: &[Point]) -> bool {
        let mut crossings = Vec::new();
        for (y, row) in self.cells.chunks_exact(self.width).enumerate() {
            crossings.clear();
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                let (a, b) = if a[1] <= b[1] { (a, b) } else { (b, a) };
                if !(a[1]..b[1]).contains(&(y as u32)) {
                    continue;
                }
                let dy = i64::from(b[1] - a[1]);
                let dx = i64::from(b[0]) - i64::from(a[0]);
                let x0 = i64::from(a[0]) * dy + (y as i64 - i64::from(a[1])) * dx;
                let x1 = x0 + dx;
                crossings.push((x0 + x1, dy, (x0.max(x1) + dy - 1) / dy, x0.min(x1) / dy));
            }
            crossings.sort_unstable_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
            let mut end = 0;
            for span in crossings.chunks_exact(2) {
                // Count a source texel as covered only when its entire unit square
                // fits between the two edges throughout this horizontal pixel strip.
                let start = span[0].2 as usize;
                let stop = span[1].3 as usize;
                if stop <= start {
                    continue;
                }
                if row[end..start].contains(&1) {
                    return false;
                }
                end = stop;
            }
            if row[end..].contains(&1) {
                return false;
            }
        }
        true
    }
}

// Bridge the smallest inward corner first. An empty exterior triangle can be
// added without cutting a visible pixel or crossing a different boundary edge.
fn fit_budget(ring: &mut Vec<Point>, limit: usize) -> bool {
    while ring.len() > limit {
        let n = ring.len();
        let corner = (0..n)
            .filter_map(|i| {
                let [a, b, c] = [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
                let area = cross(a, b, c);
                if area > 0
                    || ring.iter().any(|&p| {
                        p != a
                            && p != b
                            && p != c
                            && cross(a, b, p) <= 0
                            && cross(b, c, p) <= 0
                            && cross(c, a, p) <= 0
                    })
                {
                    return None;
                }
                Some((-area, i))
            })
            .min();
        let Some((_, i)) = corner else { return false };
        ring.remove(i);
    }
    true
}

pub(super) fn fit(image: &RgbaImage, crop: Rect, limit: usize, mut best: Vec<Point>) -> Vec<Point> {
    let left = best.iter().map(|p| p[0]).min().unwrap();
    let top = best.iter().map(|p| p[1]).min().unwrap();
    let width = best.iter().map(|p| p[0]).max().unwrap() - left;
    let height = best.iter().map(|p| p[1]).max().unwrap() - top;
    let mut cells = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height {
        for x in 0..width {
            cells.push(u8::from(
                image[(crop.x + left + x, crop.y + top + y)][3] != 0,
            ));
        }
    }
    let mut grid = Grid {
        width: width as usize,
        height: height as usize,
        cells,
    };
    let mut step = 1;
    while grid.width > 1 && grid.height > 1 {
        let budget = limit.saturating_mul(2);
        // Keep the native pixel trace long enough to identify diagonal faces.
        // Pathological borders fall back to the bounded coarser search below.
        let trace_limit = if step == 1 { budget.max(8192) } else { budget };
        if let Some(mut ring) = grid.exterior(trace_limit) {
            if step == 1 && ring.len() > limit {
                let (padded, origin) = grid.with_filter_margin([left, top], crop);
                if let Some(trace) = padded.exterior(trace_limit) {
                    let bounds = [padded.width as u32, padded.height as u32];
                    let convex_area = twice_area(&best);
                    // Clipping an inclined edge to the sprite can introduce temporary
                    // corners. Apply the user's budget to the finished, reduced mesh.
                    let fitted =
                        super::slopes::candidates(trace, bounds, limit.max(16), convex_area);
                    for mut candidate in fitted {
                        let reduced =
                            super::slopes::simplify(&candidate, bounds, convex_area, limit, 10.0);
                        if reduced.len() < candidate.len()
                            && reduced.len() <= limit
                            && padded.covers_all(&reduced)
                        {
                            candidate = reduced;
                        } else if candidate.len() > limit || !padded.covers_all(&candidate) {
                            continue;
                        }
                        for p in &mut candidate {
                            p[0] += origin[0];
                            p[1] += origin[1];
                        }
                        return candidate;
                    }
                }
            }
            if ring.len() <= budget && grid.covers_all(&ring) {
                for [x, y] in &mut ring {
                    *x = left + (*x * step).min(width);
                    *y = top + (*y * step).min(height);
                }
                let exact = step == 1 && ring.len() <= limit;
                if fit_budget(&mut ring, limit) && twice_area(&ring) < twice_area(&best) {
                    best = ring;
                    if exact {
                        break;
                    }
                }
            }
        }
        grid = grid.coarsen();
        step *= 2;
    }
    best
}
