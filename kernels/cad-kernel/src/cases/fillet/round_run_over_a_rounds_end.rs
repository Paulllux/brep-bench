//! The box from the origin to (30, 20, 12), its edge along x at y = 0, z = 12 rounded to 4; then
//! the rim of its end at x = 30 where it meets the top, the round and the front (one chain tangent
//! throughout) rounded to 3/2, a quarter torus over the round's end.
use crate::sketch::{block, named, rolled};
use cad_kernel::geom::tolerance;
use cad_kernel::query::Located;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

/// The edges of `b` through the points `at`, one each.
fn edges_through(b: &Brep, at: &[[f64; 3]]) -> Result<Vec<usize>, String> {
    let tol = tolerance(b.size());
    let located = Located::new(b, tol);
    at.iter().map(|&p| {
        (0..b.edges().len() as u32)
            .find(|&e| located.edge_gap(e, p) <= tol && located.nearest(e, p).1 <= tol)
            .map(|e| e as usize)
            .ok_or_else(|| format!("no edge through {p:?}"))
    }).collect()
}

pub fn build() -> Result<Brep, String> {
    // each face named apart: a round reads faces of one name as pieces of one face
    let body = named(block([0., 0., 0.], [30., 20., 12.])?);
    let body = named(rounded(&body, &edges_through(&body, &[[15., 0., 12.]])?, 4., tolerance(body.size()))?);
    // the end's rim: the top's edge, the quarter circle (its middle at 45°) and the front's edge
    let h = 4. - 4. * std::f64::consts::FRAC_1_SQRT_2;
    // `rounds::rounded` takes straight edges only, so each of the rim's three is rolled against
    // the rounded box as it stands (`fillet::roll`) and its piece taken off in turn
    rolled(&body, &[[30., 12., 12.], [30., h, 12. - h], [30., 0., 4.]], 1.5)
}
