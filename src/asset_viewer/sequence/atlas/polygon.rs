use super::{Options, Rect};
use image::RgbaImage;

type Point = [u32; 2];
type Span = (u32, u32); // Half-open vertical span in one pixel column.
pub(super) type Profile = Vec<Span>;

fn cross(a: Point, b: Point, c: Point) -> i64 {
    let dx = |p: Point| i64::from(p[0]) - i64::from(a[0]);
    let dy = |p: Point| i64::from(p[1]) - i64::from(a[1]);
    dx(b) * dy(c) - dy(b) * dx(c)
}

fn hull(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_unstable();
    points.dedup();
    let mut vertices = Vec::new();
    for pass in 0..2 {
        let start = vertices.len();
        for &p in &points {
            while vertices.len() >= start + 2
                && cross(
                    vertices[vertices.len() - 2],
                    vertices[vertices.len() - 1],
                    p,
                ) <= 0
            {
                vertices.pop();
            }
            vertices.push(p);
        }
        vertices.pop();
        if pass == 0 {
            points.reverse();
        }
    }
    vertices
}

fn twice_area(points: &[Point]) -> i64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| i64::from(a[0]) * i64::from(b[1]) - i64::from(a[1]) * i64::from(b[0]))
        .sum()
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Last lattice point towards the neighbour that is still outside this supporting line.
// Both endpoints of the new cut stay outside, so its entire removed triangle is empty.
fn cut_endpoint(corner: Point, neighbour: Point, outside: i64, neighbour_side: i64) -> Point {
    if neighbour_side <= 0 {
        return neighbour;
    }
    let steps = i64::from(gcd(
        corner[0].abs_diff(neighbour[0]),
        corner[1].abs_diff(neighbour[1]),
    ));
    let take = outside * steps / (outside + neighbour_side);
    std::array::from_fn(|i| {
        (i64::from(corner[i]) + (i64::from(neighbour[i]) - i64::from(corner[i])) / steps * take)
            as u32
    })
}

fn cut_corners(exact: &[Point], mut outer: Vec<Point>, limit: usize) -> Vec<Point> {
    for _ in 0..limit * 2 {
        let mut best_gain = 0;
        let mut best = None;
        for i in 0..outer.len() {
            let prev = outer[(i + outer.len() - 1) % outer.len()];
            let corner = outer[i];
            let next = outer[(i + 1) % outer.len()];
            for (&a, &b) in exact.iter().zip(exact.iter().cycle().skip(1)) {
                let outside = -cross(a, b, corner);
                if outside <= 0 {
                    continue;
                }
                let p = cut_endpoint(corner, prev, outside, cross(a, b, prev));
                let q = cut_endpoint(corner, next, outside, cross(a, b, next));
                if outer.len() == limit && p != prev && q != next {
                    continue;
                }
                let gain = cross(p, corner, q);
                if gain > best_gain {
                    best_gain = gain;
                    best = Some((i, p, q));
                }
            }
        }
        let Some((i, p, q)) = best else { break };
        outer.splice(i..=i, [p, q]);
        outer = hull(outer);
    }
    outer
}

// Fit a convex integer mesh around the complete squares of every nonzero-alpha pixel.
pub(super) fn outline(image: &RgbaImage, crop: Rect, limit: usize) -> Vec<Point> {
    let mut rows = Vec::new();
    for y in 0..crop.h {
        let mut left = crop.w;
        let mut right = 0;
        for x in 0..crop.w {
            if image[(crop.x + x, crop.y + y)][3] > 0 {
                left = left.min(x);
                right = x + 1;
            }
        }
        if right != 0 {
            rows.push((y, left, right));
        }
    }
    if rows.is_empty() {
        return vec![[0, 0], [crop.w, 0], [crop.w, crop.h], [0, crop.h]];
    }
    let mut band_height = 1;
    let mut exact = Vec::new();
    loop {
        let mut points = Vec::new();
        let mut i = 0;
        while i < rows.len() {
            let (top, mut left, mut right) = rows[i];
            let mut bottom = top + 1;
            i += 1;
            while i < rows.len() && rows[i].0 / band_height == top / band_height {
                let (y, l, r) = rows[i];
                left = left.min(l);
                right = right.max(r);
                bottom = y + 1;
                i += 1;
            }
            points.extend([[left, top], [right, top], [right, bottom], [left, bottom]]);
        }
        let polygon = hull(points);
        if polygon.len() <= limit {
            if band_height == 1 {
                return polygon;
            }
            let left = exact.iter().map(|p: &Point| p[0]).min().unwrap();
            let right = exact.iter().map(|p| p[0]).max().unwrap();
            let top = rows[0].0;
            let bottom = rows.last().unwrap().0 + 1;
            let bbox = vec![[left, top], [right, top], [right, bottom], [left, bottom]];
            let from_box = cut_corners(&exact, bbox, limit);
            let from_bands = cut_corners(&exact, polygon, limit);
            return if twice_area(&from_box) < twice_area(&from_bands) {
                from_box
            } else {
                from_bands
            };
        }
        if band_height == 1 {
            exact = polygon;
        }
        band_height *= 2;
    }
}

pub(in crate::asset_viewer::sequence) fn contains(vertices: &[Point], point: [f32; 2]) -> bool {
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .all(|(a, b)| {
            (b[0] as f32 - a[0] as f32) * (point[1] - a[1] as f32)
                >= (b[1] as f32 - a[1] as f32) * (point[0] - a[0] as f32)
        })
}

#[cfg(test)]
mod outline_tests {
    use super::*;

    #[test]
    fn eight_vertices_follow_bevels_and_preserve_faint_edges() {
        let (w, h) = (158, 100);
        let image = RgbaImage::from_fn(w, h, |x, y| {
            let dx = x.min(w - 1 - x);
            let dy = y.min(h - 1 - y);
            image::Rgba([80, 54, 42, if dx + 2 * dy >= 66 { 1 } else { 0 }])
        });
        let crop = Rect { x: 0, y: 0, w, h };
        let exact = outline(&image, crop, usize::MAX);
        let fitted = outline(&image, crop, 8);
        assert!(fitted.len() <= 8);
        for &p in &exact {
            assert!(contains(&fitted, [p[0] as f32, p[1] as f32]));
        }
        // All four long diagonal faces should survive the vertex budget.
        assert!(twice_area(&fitted) * 100 <= twice_area(&exact) * 102);
    }
}

pub(super) fn profile(vertices: &[Point], width: u32) -> Profile {
    let mut spans = vec![(u32::MAX, 0); width as usize];
    for (&a, &b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
        let (a, b) = if a[0] <= b[0] { (a, b) } else { (b, a) };
        let dx = i64::from(b[0] - a[0]);
        let dy = i64::from(b[1]) - i64::from(a[1]);
        for x in a[0]..b[0] {
            let y0 = i64::from(a[1]) * dx + i64::from(x - a[0]) * dy;
            let y1 = y0 + dy;
            let span = &mut spans[x as usize];
            span.0 = span.0.min((y0.min(y1) / dx) as u32);
            span.1 = span.1.max(((y0.max(y1) + dx - 1) / dx) as u32);
        }
    }
    spans
}

pub(super) fn dilate(spans: &[Span], edge: u32) -> Profile {
    let mut result = vec![(u32::MAX, 0); spans.len() + 2 * edge as usize];
    for (x, &(top, bottom)) in spans.iter().enumerate().filter(|(_, s)| s.0 < s.1) {
        for target in &mut result[x..=x + 2 * edge as usize] {
            target.0 = target.0.min(top);
            target.1 = target.1.max(bottom + 2 * edge);
        }
    }
    result
}

pub(super) fn pack(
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
        let spans = &profiles[i];
        let last_x = width.checked_sub(w)?;
        let step = (last_x / 512).max(1) as usize;
        let mut best = None;
        for x in (0..=last_x).step_by(step).chain(std::iter::once(last_x)) {
            let mut y = 0;
            for (dx, &(top, bottom)) in spans.iter().enumerate() {
                if top < bottom {
                    y = y.max(skyline[x as usize + dx].saturating_sub(top));
                }
            }
            if y + h > options.max_height {
                continue;
            }
            let score = (used_h.max(y + h), y, used_w.max(x + w), x);
            if best.is_none_or(|previous| score < previous) {
                best = Some(score);
            }
        }
        let (height, y, extent, x) = best?;
        used_w = extent;
        used_h = height;
        positions[i] = (x, y);
        for (dx, &(top, bottom)) in spans.iter().enumerate() {
            if top >= bottom {
                continue;
            }
            let column = x + dx as u32;
            let left = column.saturating_sub(options.spacing) as usize;
            let right = (column + options.spacing).min(width - 1) as usize;
            for value in &mut skyline[left..=right] {
                *value = (*value).max(y + bottom + options.spacing);
            }
        }
    }
    options
        .output_size(used_w, used_h)
        .map(|size| (size, positions))
}
