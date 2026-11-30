/// For each position q, visits the site p minimizing cost[p] + (q - p)².
/// The lower envelope of parabolas is computed in linear time for finite costs.
pub(crate) fn nearest_sites(
    cost: &[f32],
    sites: &mut [usize],
    cuts: &mut [f32],
    mut visit: impl FnMut(usize, usize),
) {
    let mut last = 0;
    sites[0] = 0;
    cuts[0] = f32::NEG_INFINITY;
    for q in 1..cost.len() {
        let mut crossing;
        loop {
            let p = sites[last];
            crossing = (cost[q] - cost[p]) / (2. * (q - p) as f32) + (q + p) as f32 / 2.;
            if crossing > cuts[last] {
                break;
            }
            last -= 1;
        }
        last += 1;
        sites[last] = q;
        cuts[last] = crossing;
    }
    let mut active = 0;
    for q in 0..cost.len() {
        while active < last && cuts[active + 1] < q as f32 {
            active += 1;
        }
        visit(q, sites[active]);
    }
}
