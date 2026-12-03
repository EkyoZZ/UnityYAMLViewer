use super::{Point, cross, twice_area};

// Split a closed pixel boundary at its most pronounced bends (Douglas–Peucker).
// Each straight support then moves outward until its whole boundary arc is inside.
type XY = [f64; 2];

struct Support {
    normal: XY,
    offset: f64,
}

fn support(arc: &[Point], rounding_margin: f64) -> Support {
    let a = arc[0];
    let b = arc[arc.len() - 1];
    let nx = i64::from(a[1]) - i64::from(b[1]);
    let ny = i64::from(b[0]) - i64::from(a[0]);
    let offset = arc
        .iter()
        .map(|p| nx * i64::from(p[0]) + ny * i64::from(p[1]))
        .min()
        .unwrap();
    // Leave half a pixel on oblique supports for rounding the two endpoints.
    let margin = if nx != 0 && ny != 0 {
        (nx.abs() + ny.abs()) as f64 * rounding_margin
    } else {
        0.0
    };
    Support {
        normal: [nx as f64, ny as f64],
        offset: offset as f64 - margin,
    }
}

fn intersection(a: &Support, b: &Support) -> Option<XY> {
    let [ax, ay] = a.normal;
    let [bx, by] = b.normal;
    let det = ax * by - ay * bx;
    (det != 0.0).then(|| {
        [
            (a.offset * by - ay * b.offset) / det,
            (ax * b.offset - a.offset * bx) / det,
        ]
    })
}

fn clip(points: &[XY], axis: usize, bound: f64, sign: f64) -> Vec<XY> {
    let mut clipped = Vec::new();
    for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
        let inside = |p: &XY| (p[axis] - bound) * sign >= 0.0;
        if inside(a) != inside(b) {
            let t = (bound - a[axis]) / (b[axis] - a[axis]);
            let mut p = *a;
            p[axis] = bound;
            p[1 - axis] += t * (b[1 - axis] - a[1 - axis]);
            clipped.push(p);
        }
        if inside(b) {
            clipped.push(*b);
        }
    }
    clipped
}

fn lattice_ring(lines: &[Support], bounds: Point) -> Option<Vec<Point>> {
    let mut points: Vec<_> = lines
        .iter()
        .zip(lines.iter().cycle().skip(1))
        .map(|(a, b)| intersection(a, b))
        .collect::<Option<_>>()?;
    for (axis, &max) in bounds.iter().enumerate() {
        points = clip(&points, axis, 0.0, 1.0);
        points = clip(&points, axis, f64::from(max), -1.0);
    }
    let mut ring = Vec::new();
    for i in 0..points.len() {
        let a = points[(i + points.len() - 1) % points.len()];
        let b = points[i];
        let c = points[(i + 1) % points.len()];
        let mut p = b.map(f64::round);
        // On a clipping edge extend the wall segment, keeping the oblique face outside.
        for axis in 0..2 {
            if b[axis] == 0.0 || b[axis] == f64::from(bounds[axis]) {
                let j = 1 - axis;
                let other = if a[axis] == b[axis] { a } else { c };
                if other[axis] == b[axis] && other[j] != b[j] {
                    p[j] = if other[j] < b[j] {
                        b[j].ceil()
                    } else {
                        b[j].floor()
                    };
                }
            }
        }
        ring.push(std::array::from_fn(|axis| {
            p[axis].clamp(0.0, f64::from(bounds[axis])) as u32
        }));
    }
    ring.dedup();
    if ring.first() == ring.last() {
        ring.pop();
    }
    Some(ring)
}

fn simple(ring: &[Point]) -> bool {
    let edges = || {
        ring.iter()
            .copied()
            .zip(ring.iter().copied().cycle().skip(1))
    };
    for (i, (a, b)) in edges().enumerate() {
        for (j, (c, d)) in edges().enumerate().skip(i + 2) {
            if i == 0 && j + 1 == ring.len() {
                continue;
            }
            if (0..2).any(|k| a[k].max(b[k]) < c[k].min(d[k]) || c[k].max(d[k]) < a[k].min(b[k])) {
                continue;
            }
            if cross(a, b, c).signum() * cross(a, b, d).signum() <= 0
                && cross(c, d, a).signum() * cross(c, d, b).signum() <= 0
            {
                return false;
            }
        }
    }
    true
}

fn deviation(a: Point, b: Point, p: Point) -> f64 {
    let dx = f64::from(b[0]) - f64::from(a[0]);
    let dy = f64::from(b[1]) - f64::from(a[1]);
    let x = f64::from(p[0]) - f64::from(a[0]);
    let y = f64::from(p[1]) - f64::from(a[1]);
    let t = ((x * dx + y * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - t * dx).powi(2) + (y - t * dy).powi(2)
}

fn shallow_turn(a: Point, b: Point, c: Point) -> bool {
    let dot: i64 = (0..2)
        .map(|i| (i64::from(b[i]) - i64::from(a[i])) * (i64::from(c[i]) - i64::from(b[i])))
        .sum();
    dot > 0 && 5 * cross(a, b, c).abs() <= dot
}

// Two consecutive corners can often become one by extending the adjoining
// faces. Test the existing endpoints as well as the lattice points around
// that intersection. Crop-edge corners then stay on the edge of the sprite.
fn merged_corners(p: Point, a: Point, b: Point, q: Point, bounds: Point) -> Vec<Point> {
    let mut points = vec![a, b];
    if let Some([x, y]) = intersection(&support(&[p, a], 0.0), &support(&[b, q], 0.0)) {
        for x in [x.floor(), x.ceil()] {
            for y in [y.floor(), y.ceil()] {
                if (0.0..=f64::from(bounds[0])).contains(&x)
                    && (0.0..=f64::from(bounds[1])).contains(&y)
                {
                    let point = [x as u32, y as u32];
                    if !points.contains(&point) {
                        points.push(point);
                    }
                }
            }
        }
    }
    points
}

pub(super) fn simplify(
    fitted: &[Point],
    bounds: Point,
    convex_area: i64,
    limit: usize,
    max_drift: f64,
) -> Vec<Point> {
    let mut ring = fitted.to_vec();
    let initial_area = twice_area(fitted);
    // Cap added transparent space across all merges, including successive
    // merges along the same face. Prefer the least area increase per vertex.
    let shallow_area_limit = convex_area.min(initial_area + initial_area / 16);
    let mut enforce_budget = false;
    while ring.len() > 3 {
        let count = ring.len();
        let current_area = twice_area(&ring);
        let mut smallest = if enforce_budget {
            convex_area
        } else {
            shallow_area_limit
        } + 1;
        let mut best = None;
        for i in 0..count {
            let [p, a, b, q] = [count - 1, 0, 1, 2].map(|off| ring[(i + off) % count]);
            let shallow = shallow_turn(p, a, b) || shallow_turn(a, b, q);
            // Rasterizing a sharp corner can replace its tip with a short bevel.
            // An unfiltered pixel trace can also have a unit stair at the tip.
            let length_sq = a[0].abs_diff(b[0]).pow(2) + a[1].abs_diff(b[1]).pow(2);
            let short_bevel = length_sq <= 36 && cross(p, a, b) > 0 && cross(a, b, q) > 0;
            // A grid stair joins parallel horizontal or vertical runs moving
            // in the same direction. Opposing runs can enclose a narrow slit.
            let pixel_step = length_sq == 1
                && (p[0] == a[0] || p[1] == a[1])
                && (0..2).all(|axis| a[axis].cmp(&p[axis]) == q[axis].cmp(&b[axis]));
            if !enforce_budget && !shallow && !short_bevel && !pixel_step {
                continue;
            }
            let span = f64::from(p[0].abs_diff(q[0])).hypot(f64::from(p[1].abs_diff(q[1])));
            // Limit sideways drift on both short and long faces. Keep distinct
            // inward corners anchored even if their adjacent edge is nearly flat.
            let tolerance_sq = if shallow {
                (span * 0.05).clamp(1.5, max_drift).powi(2)
            } else {
                1.5_f64.powi(2)
            };
            for n in merged_corners(p, a, b, q, bounds) {
                if n == p || n == q {
                    continue;
                }
                if [a, b]
                    .into_iter()
                    .any(|v| cross(p, n, v) < 0 || cross(n, q, v) < 0)
                {
                    continue;
                }
                if !enforce_budget
                    && [(p, a, b), (a, b, q)].into_iter().any(|(left, v, right)| {
                        cross(left, v, right) < 0
                            && deviation(left, right, v) > 1.0
                            && (v[0].abs_diff(n[0]).pow(2) + v[1].abs_diff(n[1]).pow(2)) > 1
                    })
                {
                    continue;
                }
                if !enforce_budget
                    && ([a, b]
                        .into_iter()
                        .any(|v| deviation(p, n, v).min(deviation(n, q, v)) > tolerance_sq)
                        || deviation(p, a, n)
                            .min(deviation(a, b, n))
                            .min(deviation(b, q, n))
                            > tolerance_sq)
                {
                    continue;
                }
                if !enforce_budget
                    && n != a
                    && n != b
                    && !fitted
                        .iter()
                        .zip(fitted.iter().cycle().skip(1))
                        .any(|(&u, &v)| deviation(u, v, n) <= max_drift * max_drift)
                {
                    continue;
                }
                let mut trial = ring.clone();
                trial[i] = n;
                trial.remove((i + 1) % count);
                let area = twice_area(&trial);
                if (current_area..smallest).contains(&area) && simple(&trial) {
                    smallest = area;
                    best = Some(trial);
                }
            }
        }
        if let Some(reduced) = best {
            ring = reduced;
            if enforce_budget && ring.len() <= limit {
                break;
            }
        } else if !enforce_budget && ring.len() > limit {
            // A smaller budget may require closing a notch. Choose the outward
            // merge that adds the least empty area before falling back to a hull.
            enforce_budget = true;
        } else {
            break;
        }
    }
    ring
}

pub(super) fn candidates(
    mut trace: Vec<Point>,
    bounds: Point,
    limit: usize,
    max_area: i64,
) -> Vec<Vec<Point>> {
    let farthest = |p: Point, points: &[Point]| {
        points
            .iter()
            .enumerate()
            .max_by_key(|(_, q)| p[0].abs_diff(q[0]).pow(2) + p[1].abs_diff(q[1]).pow(2))
            .unwrap()
            .0
    };
    let start = farthest(trace[0], &trace);
    trace.rotate_left(start);
    let mut cuts = vec![0, farthest(trace[0], &trace), trace.len()];
    trace.push(trace[0]);
    let mut result = Vec::new();
    while cuts.len() <= limit {
        let mut split = None;
        let mut largest = 1.0; // A pixel staircase along a straight face needs no extra corner.
        for (i, pair) in cuts.windows(2).enumerate() {
            let (start, end) = (pair[0], pair[1]);
            for j in start + 1..end {
                let error = deviation(trace[start], trace[end], trace[j]);
                if error > largest {
                    largest = error;
                    split = Some((i + 1, j));
                }
            }
        }
        let Some((at, index)) = split else {
            break;
        };
        cuts.insert(at, index);
        for margin in [0.0, 0.5] {
            let lines: Vec<_> = cuts
                .windows(2)
                .map(|p| support(&trace[p[0]..=p[1]], margin))
                .collect();
            if let Some(ring) = lattice_ring(&lines, bounds) {
                let area = twice_area(&ring);
                if (3..=limit).contains(&ring.len())
                    && (1..max_area).contains(&area)
                    && simple(&ring)
                {
                    result.push(ring);
                }
            }
        }
    }
    result.sort_by_key(|ring| (twice_area(ring), ring.len()));
    result
}

#[cfg(test)]
mod tests {
    use super::super::{contains, triangulate};
    use super::*;

    #[test]
    fn shallow_turns_merge_without_closing_notches_in_any_orientation() {
        let mut outline = [
            [3, 2],
            [42, 0],
            [65, 0],
            [85, 17],
            [110, 0],
            [148, 0],
            [152, 96],
            [152, 128],
            [98, 128],
            [82, 96],
            [56, 96],
            [34, 128],
            [0, 128],
            [0, 84],
        ];
        let mut notches = [[85, 8], [70, 114]];
        for _ in 0..4 {
            let reduced = simplify(&outline, [160, 160], 2 * 160 * 160, 16, 10.0);
            assert!(reduced.len() <= 11);
            assert!(
                outline
                    .iter()
                    .all(|p| contains(&reduced, p.map(|v| v as f32)))
            );
            assert!(
                notches
                    .iter()
                    .all(|p| !contains(&reduced, p.map(|v| v as f32)))
            );
            assert_eq!(triangulate(&reduced).unwrap().len(), reduced.len() - 2);
            let eight = simplify(&outline, [160, 160], 2 * 160 * 160, 8, 10.0);
            assert!(eight.len() <= 8);
            assert!(
                outline
                    .iter()
                    .all(|p| contains(&eight, p.map(|v| v as f32)))
            );
            assert!(
                notches
                    .iter()
                    .any(|p| !contains(&eight, p.map(|v| v as f32)))
            );
            outline = outline.map(|[x, y]| [160 - y, x]);
            notches = notches.map(|[x, y]| [160 - y, x]);
        }
    }
}
