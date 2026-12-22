//! Every place the centre of a box 5 × 3 × 2 along u, v and w, grown by 1/2, can stand with the box
//! touching or overlapping the box 8 × 6 × 4 along x, y and z grown by 1 about the origin: the sum
//! of the two boxes, each its own mirror image in its centre, grown by 3/2.
use cad_kernel::build::hull;
use cad_kernel::geom::V;
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, scale};

/// The first box's half edges and the second's: half its sides along (1, 8, −4)/9, (8, 1, 4)/9 and
/// (4, −4, −7)/9.
const FIRST: [V; 3] = [[4., 0., 0.], [0., 3., 0.], [0., 0., 2.]];
const SECOND: [V; 3] = [[2.5 / 9., 20. / 9., -10. / 9.], [12. / 9., 1.5 / 9., 6. / 9.],
                        [4. / 9., -4. / 9., -7. / 9.]];
const GROWTH: f64 = 1. + 0.5;

/// The corners of the box about the origin with these half edges.
fn corners(half: [V; 3]) -> Vec<V> {
    half.iter().fold(vec![[0.; 3]], |at, &h| {
        at.iter().flat_map(|&p| [add(p, h), add(p, scale(h, -1.))]).collect()
    })
}

pub fn build() -> Result<Brep, String> {
    // two convex solids' sum is the hull of their corners' sums
    let second = corners(SECOND);
    let sums: Vec<V> =
        corners(FIRST).iter().flat_map(|&p| second.iter().map(move |&q| add(p, q))).collect();
    Ok(grown(&hull(&sums)?, GROWTH, Join::Round)?)
}
