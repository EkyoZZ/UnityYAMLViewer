use super::Point;
use crate::asset_viewer::sequence::atlas::Options;

type Span = (u32, u32);

// Consecutive pixel columns with the same disjoint, half-open vertical spans.
struct Band {
    left: u32,
    right: u32,
    spans: Vec<Span>,
}

#[derive(Default)]
pub(in crate::asset_viewer::sequence::atlas) struct Profile {
    bands: Vec<Band>,
}

fn insert_span(spans: &mut Vec<Span>, (top, bottom): Span) {
    let start = spans.partition_point(|&(_, b)| b < top);
    let end = start + spans[start..].partition_point(|&(t, _)| t <= bottom);
    if start == end {
        spans.insert(start, (top, bottom));
    } else {
        let merged = (top.min(spans[start].0), bottom.max(spans[end - 1].1));
        spans[start] = merged;
        spans.drain(start + 1..end);
    }
}

impl Profile {
    fn column(&mut self, x: u32, spans: &[Span]) {
        if spans.is_empty() {
            return;
        }
        if let Some(last) = self.bands.last_mut() {
            if last.right == x && last.spans == spans {
                last.right += 1;
                return;
            }
        }
        self.bands.push(Band {
            left: x,
            right: x + 1,
            spans: spans.to_vec(),
        });
    }

    // Vertices lie on integer pixel edges. Within each open unit column edges
    // cannot cross. Sort by their midpoint, pair by parity, then round both
    // ends outward to reserve every pixel square intersected by the mesh.
    pub(in crate::asset_viewer::sequence::atlas) fn from_outline(
        vertices: &[Point],
        width: u32,
    ) -> Self {
        let mut profile = Self::default();
        let mut crossings = Vec::new();
        let mut spans = Vec::new();
        for x in 0..width {
            crossings.clear();
            spans.clear();
            for (&a, &b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
                let (a, b) = if a[0] <= b[0] { (a, b) } else { (b, a) };
                if !(a[0]..b[0]).contains(&x) {
                    continue;
                }
                let dx = i64::from(b[0] - a[0]);
                let dy = i64::from(b[1]) - i64::from(a[1]);
                let y0 = i64::from(a[1]) * dx + i64::from(x - a[0]) * dy;
                let y1 = y0 + dy;
                crossings.push((y0 + y1, dx, y0.min(y1) / dx, (y0.max(y1) + dx - 1) / dx));
            }
            crossings.sort_unstable_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
            for pair in crossings.chunks_exact(2) {
                insert_span(&mut spans, (pair[0].2 as u32, pair[1].3 as u32));
            }
            profile.column(x, &spans);
        }
        profile
    }

    pub(in crate::asset_viewer::sequence::atlas) fn padded(self, edge: u32) -> Self {
        if edge == 0 {
            return self;
        }
        let width = self.bands.last().map_or(0, |band| band.right) + 2 * edge;
        let mut columns = vec![Vec::new(); width as usize];
        for band in &self.bands {
            for column in &mut columns[band.left as usize..(band.right + 2 * edge) as usize] {
                for &(top, bottom) in &band.spans {
                    insert_span(column, (top, bottom + 2 * edge));
                }
            }
        }
        let mut result = Self::default();
        for (x, spans) in columns.iter().enumerate() {
            result.column(x as u32, spans);
        }
        result
    }

    pub(in crate::asset_viewer::sequence::atlas) fn area(&self) -> u64 {
        self.bands
            .iter()
            .map(|band| {
                let height: u32 = band.spans.iter().map(|(top, bottom)| bottom - top).sum();
                u64::from(band.right - band.left) * u64::from(height)
            })
            .sum()
    }

    pub(in crate::asset_viewer::sequence::atlas) fn row(
        &self,
        y: u32,
    ) -> impl Iterator<Item = std::ops::Range<u32>> + '_ {
        self.bands
            .iter()
            .filter(move |band| {
                band.spans
                    .iter()
                    .any(|&(top, bottom)| (top..bottom).contains(&y))
            })
            .map(|band| band.left..band.right)
    }
}

#[derive(Clone, Copy)]
enum Placement {
    TopFirst,
    NearestCorner,
}

impl Placement {
    fn cost(self, x: u32, y: u32) -> u32 {
        match self {
            Self::TopFirst => y,
            Self::NearestCorner => x * x + y * y,
        }
    }
}

pub(in crate::asset_viewer::sequence::atlas) fn pack(
    sizes: &[(u32, u32)],
    profiles: &[Profile],
    orders: [&[usize]; 2],
    width: u32,
    min_height: u32,
    options: Options,
) -> Option<((u32, u32), Vec<(u32, u32)>)> {
    if !options.allow_concave {
        return orders
            .into_iter()
            .filter_map(|order| pack_convex(sizes, profiles, order, width, options))
            .min_by_key(|((w, h), _)| (w * h, w.abs_diff(*h), *h));
    }
    let compact_height = min_height.next_power_of_two();
    let heights = std::iter::once(options.max_height)
        .chain((compact_height < options.max_height).then_some(compact_height));
    let mut best = None;
    let mut best_score = (u32::MAX, u32::MAX, u32::MAX);
    for max_height in heights {
        let constrained = Options {
            max_height,
            ..options
        };
        let attempt =
            |order: &[usize], rule| pack_in_order(sizes, profiles, order, width, constrained, rule);
        let rules = [Placement::TopFirst, Placement::NearestCorner];
        let mut candidate = rules
            .into_iter()
            .flat_map(|rule| {
                orders
                    .into_iter()
                    .filter_map(move |order| attempt(order, rule))
            })
            .min_by_key(|((w, h), _)| (w * h, w.abs_diff(*h), *h));
        // Looser low-vertex meshes can block a neighbouring sprite late in
        // placement. Try a few adjacent swaps only if the full-width pass fails.
        if candidate.is_none() && width == options.max_width {
            let mut order = orders[0].to_vec();
            for i in (1..order.len()).rev().take(4) {
                order.swap(i - 1, i);
                candidate = rules.into_iter().find_map(|rule| attempt(&order, rule));
                if candidate.is_some() {
                    break;
                }
                order.swap(i - 1, i);
            }
        }
        if let Some(candidate) = candidate {
            let (w, h) = candidate.0;
            let score = (w * h, w.abs_diff(h), h);
            if score < best_score {
                best = Some(candidate);
                best_score = score;
            }
            if w == options.min_width && h == options.min_height {
                return best;
            }
        }
    }
    best
}

// Convex profiles occupy one span per column. Keep just the skyline, as in
// the original Polygon packer; no hole search or alternative height passes.
fn pack_convex(
    sizes: &[(u32, u32)],
    profiles: &[Profile],
    order: &[usize],
    width: u32,
    options: Options,
) -> Option<((u32, u32), Vec<(u32, u32)>)> {
    let mut skyline = vec![0u32; width as usize];
    let mut positions = vec![(0, 0); sizes.len()];
    let (mut used_w, mut used_h) = (0, 0);
    for &i in order {
        let (w, h) = sizes[i];
        let last_x = width.checked_sub(w)?;
        let step = (last_x / 512).max(1) as usize;
        let (y, x) = (0..=last_x)
            .step_by(step)
            .chain(std::iter::once(last_x))
            .filter_map(|x| {
                let mut y = 0;
                for band in &profiles[i].bands {
                    let top = band.spans[0].0;
                    for &height in &skyline[(x + band.left) as usize..(x + band.right) as usize] {
                        y = y.max(height.saturating_sub(top));
                    }
                }
                (y + h <= options.max_height).then_some((y, x))
            })
            .min()?;
        positions[i] = (x, y);
        used_w = used_w.max(x + w);
        used_h = used_h.max(y + h);
        for band in &profiles[i].bands {
            let left = (x + band.left).saturating_sub(options.spacing);
            let right = (x + band.right + options.spacing).min(width);
            for height in &mut skyline[left as usize..right as usize] {
                *height = (*height).max(y + band.spans[0].1 + options.spacing);
            }
        }
    }
    options
        .output_size(used_w, used_h)
        .map(|size| (size, positions))
}

fn pack_in_order(
    sizes: &[(u32, u32)],
    profiles: &[Profile],
    order: &[usize],
    width: u32,
    options: Options,
    placement: Placement,
) -> Option<((u32, u32), Vec<(u32, u32)>)> {
    let mut occupied: Vec<Vec<Span>> = vec![Vec::new(); width as usize];
    let mut run_end = vec![width; width as usize];
    let mut forbidden = Vec::new();
    let mut positions = vec![(0, 0); sizes.len()];
    let (mut used_w, mut used_h) = (0, 0);
    for &i in order {
        let (w, h) = sizes[i];
        let last_x = width.checked_sub(w)?;
        let y_count = options.max_height.checked_sub(h)? + 1;
        let mut best = None;
        let mut x = 0;
        while x <= last_x {
            forbidden.clear();
            let mut advance = last_x - x + 1;
            'bands: for band in &profiles[i].bands {
                let mut col = x + band.left;
                let right = x + band.right;
                advance = advance.min(run_end[col as usize] - col);
                advance = advance.min(run_end[(right - 1) as usize] - (right - 1));
                while col < right {
                    for &(a, b) in &occupied[col as usize] {
                        for &(top, bottom) in &band.spans {
                            // [y+top, y+bottom) intersects [a,b) at these integer origins.
                            let start = (a + 1).saturating_sub(bottom);
                            let end = b.saturating_sub(top).min(y_count);
                            if start < end {
                                insert_span(&mut forbidden, (start, end));
                                if forbidden.first() == Some(&(0, y_count)) {
                                    break 'bands;
                                }
                            }
                        }
                    }
                    col = run_end[col as usize];
                }
            }
            let y = match forbidden.first() {
                Some(&(0, end)) => end,
                _ => 0,
            };
            if y < y_count {
                let score = (placement.cost(x, y), x, y);
                if best.is_none_or(|previous| score < previous) {
                    best = Some(score);
                }
            }
            // Until a band enters or leaves a run of identical occupied columns,
            // exactly the same y origins are forbidden. Test the first x of each run.
            x += advance;
            if best.is_some_and(|(cost, _, _)| placement.cost(x, 0) >= cost) {
                break;
            }
        }
        let (_, x, y) = best?;
        used_w = used_w.max(x + w);
        used_h = used_h.max(y + h);
        positions[i] = (x, y);
        let gap = options.spacing;
        for band in &profiles[i].bands {
            let left = (x + band.left).saturating_sub(gap);
            let right = (x + band.right + gap).min(width);
            for column in &mut occupied[left as usize..right as usize] {
                for &(top, bottom) in &band.spans {
                    insert_span(column, ((y + top).saturating_sub(gap), y + bottom + gap));
                }
            }
        }
        for j in (0..width as usize - 1).rev() {
            run_end[j] = if occupied[j] == occupied[j + 1] {
                run_end[j + 1]
            } else {
                j as u32 + 1
            };
        }
    }
    options
        .output_size(used_w, used_h)
        .map(|size| (size, positions))
}
