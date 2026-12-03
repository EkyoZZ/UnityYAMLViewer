use super::Rect;
use image::RgbaImage;

mod contour;
mod packing;
mod slopes;
pub(super) use packing::{Profile, pack};
type Point = [u32; 2];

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

pub(super) fn outline(
    image: &RgbaImage,
    crop: Rect,
    limit: usize,
    allow_concave: bool,
) -> Vec<Point> {
    let mut rows = Vec::new();
    let mut visible = 0;
    for y in 0..crop.h {
        let mut left = crop.w;
        let mut right = 0;
        for x in 0..crop.w {
            if image[(crop.x + x, crop.y + y)][3] > 0 {
                visible += 1;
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
    let convex = convex_outline(&rows, limit, allow_concave.then_some([crop.w, crop.h]));
    if !allow_concave {
        return convex;
    }
    let fitted = if twice_area(&convex) == 2 * visible {
        convex
    } else {
        contour::fit(image, crop, limit, convex)
    };
    // The exact hull and the pixel-grid fallback can already fit the budget
    // while still containing raster steps. Clean the finished outline with
    // a pixel-scale tolerance so long, gently sloped faces stay inclined.
    slopes::simplify(
        &fitted,
        [crop.w, crop.h],
        2 * i64::from(crop.w) * i64::from(crop.h),
        limit,
        1.5,
    )
}

fn convex_outline(rows: &[(u32, u32, u32)], limit: usize, bounds: Option<Point>) -> Vec<Point> {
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
            let enclosing = if twice_area(&from_box) < twice_area(&from_bands) {
                from_box
            } else {
                from_bands
            };
            // The exact convex hull of a sloped sprite often has a few extra
            // lattice corners. Merging those can fit a small budget more
            // closely than the row bands used by the original fast packer.
            if let Some(bounds) = bounds
                && exact.len() <= limit.max(16) * 2
            {
                let reduced = hull(slopes::simplify(
                    &exact,
                    bounds,
                    twice_area(&enclosing),
                    limit,
                    10.0,
                ));
                if reduced.len() <= limit
                    && twice_area(&reduced) <= twice_area(&enclosing)
                    && exact
                        .iter()
                        .all(|p| contains(&reduced, p.map(|v| v as f32)))
                {
                    return reduced;
                }
            }
            return enclosing;
        }
        if band_height == 1 {
            exact = polygon;
        }
        band_height *= 2;
    }
}

pub(in crate::asset_viewer::sequence) fn contains(vertices: &[Point], point: [f32; 2]) -> bool {
    let [x, y] = point.map(f64::from);
    let mut inside = false;
    for (a, b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
        let [ax, ay] = a.map(f64::from);
        let [bx, by] = b.map(f64::from);
        let side = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
        if side == 0.0
            && (ax.min(bx)..=ax.max(bx)).contains(&x)
            && (ay.min(by)..=ay.max(by)).contains(&y)
        {
            return true;
        }
        if (ay > y) != (by > y) && (side > 0.0) == (by > ay) {
            inside = !inside;
        }
    }
    inside
}

// The input winds positively in image coordinates. Preserve that order so the
// exported triangles wind clockwise after conversion to Unity's bottom-left origin.
pub(in crate::asset_viewer) fn triangulate(vertices: &[Point]) -> Option<Vec<[usize; 3]>> {
    let n = vertices.len();
    if n >= 3
        && (0..n).all(|i| cross(vertices[i], vertices[(i + 1) % n], vertices[(i + 2) % n]) > 0)
    {
        return Some((1..n - 1).map(|i| [0, i, i + 1]).collect());
    }
    let mut ring: Vec<_> = (0..vertices.len()).collect();
    let mut triangles = Vec::new();
    while ring.len() >= 3 {
        let n = ring.len();
        let ear = (0..n).find_map(|i| {
            let indices = [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
            let [a, b, c] = indices.map(|j| vertices[j]);
            if cross(a, b, c) <= 0
                || ring.iter().any(|j| {
                    let p = vertices[*j];
                    !indices.contains(j)
                        && cross(a, b, p) >= 0
                        && cross(b, c, p) >= 0
                        && cross(c, a, p) >= 0
                })
            {
                return None;
            }
            Some((i, indices))
        })?;
        triangles.push(ear.1);
        ring.remove(ear.0);
    }
    (!triangles.is_empty()).then_some(triangles)
}

#[cfg(test)]
mod outline_tests {
    use super::*;

    #[test]
    fn raster_bevel_merges_below_the_vertex_limit_but_a_deeper_cut_remains() {
        let crop = Rect {
            x: 0,
            y: 0,
            w: 24,
            h: 20,
        };
        for bevel in [1, 6] {
            let image = RgbaImage::from_fn(crop.w, crop.h, |x, y| {
                image::Rgba([0, 200, 120, u8::from(crop.w - 1 - x + y >= bevel)])
            });
            let original = outline(&image, crop, 12, false);
            assert_eq!(original.len(), 5);
            let fitted = outline(&image, crop, 12, true);
            assert_eq!(fitted.len(), if bevel == 1 { 4 } else { 5 });
            assert_eq!(contains(&fitted, [24., 0.]), bevel == 1);
            assert!(
                original
                    .iter()
                    .all(|p| contains(&fitted, p.map(|v| v as f32)))
            );
        }
    }

    #[test]
    fn limited_mesh_preserves_islands_and_reserves_closed_holes() {
        let crop = Rect {
            x: 3,
            y: 2,
            w: 32,
            h: 31,
        };
        let image = RgbaImage::from_fn(40, 36, |x, y| {
            let frame = (4..29).contains(&x)
                && (4..25).contains(&y)
                && !((8..25).contains(&x) && (7..21).contains(&y));
            let island = (30..33).contains(&x) && (27..30).contains(&y);
            image::Rgba([70, 30, 110, u8::from(frame || island)])
        });
        for limit in [4, 6, 8, 16, 64] {
            let ring = outline(&image, crop, limit, true);
            assert!(ring.len() <= limit);
            assert!(contains(&ring, [12.5, 12.5]));
            let triangles = triangulate(&ring).unwrap();
            let area: i64 = triangles
                .iter()
                .map(|&[a, b, c]| {
                    let area = cross(ring[a], ring[b], ring[c]);
                    assert!(area > 0);
                    area
                })
                .sum();
            assert_eq!(area, twice_area(&ring));
            for (x, y, _) in image.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
                for [dx, dy] in [[0, 0], [1, 0], [1, 1], [0, 1]] {
                    assert!(contains(
                        &ring,
                        [(x - crop.x + dx) as f32, (y - crop.y + dy) as f32]
                    ));
                }
            }
        }
    }

    #[test]
    fn eight_vertices_follow_bevels_and_preserve_faint_edges() {
        let (w, h) = (158, 100);
        let image = RgbaImage::from_fn(w, h, |x, y| {
            let dx = x.min(w - 1 - x);
            let dy = y.min(h - 1 - y);
            image::Rgba([80, 54, 42, if dx + 2 * dy >= 66 { 1 } else { 0 }])
        });
        let crop = Rect { x: 0, y: 0, w, h };
        let fitted = outline(&image, crop, 8, true);
        assert!(fitted.len() <= 8);
        // Use the actual pixel squares as the reference. An unlimited fitted
        // outline can itself include transparent space around merged corners.
        let mut visible = 0;
        for (x, y, _) in image.enumerate_pixels().filter(|(_, _, p)| p[3] > 0) {
            visible += 1;
            for [dx, dy] in [[0, 0], [1, 0], [1, 1], [0, 1]] {
                assert!(contains(&fitted, [(x + dx) as f32, (y + dy) as f32]));
            }
        }
        // All four long diagonal faces should survive the vertex budget.
        assert!(twice_area(&fitted) * 100 <= 2 * visible * 102);
    }
}
