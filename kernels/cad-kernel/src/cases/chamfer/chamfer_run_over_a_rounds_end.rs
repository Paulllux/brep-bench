//! The box from the origin to (30, 20, 12), its edge along x at y = 0, z = 12 rounded to 4; then
//! the rim of its end at x = 30 where it meets the top, the round and the front (one chain tangent
//! throughout) chamfered 3/2 on both faces: planes along the straight edges and a quarter cone
//! about the round's axis over its end.
//!
//! Each of the rim's three edges is chamfered by `fillet::flat_along` against the rounded box as
//! it stands, and the three pieces are taken off in turn.
use crate::sketch::{block, named};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::query::Located;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // each face named apart: a round reads faces of one name as pieces of one face
    let body = named(block([0., 0., 0.], [30., 20., 12.])?);
    let tol = tolerance(body.size());
    let located = Located::new(&body, tol);
    let edge = (0..body.edges().len() as u32)
        .find(|&e| located.edge_gap(e, [15., 0., 12.]) <= tol && located.nearest(e, [15., 0., 12.]).1 <= tol)
        .ok_or("no edge along x at y = 0, z = 12")? as usize;
    let body = named(rounded(&body, &[edge], 4., tol)?);
    let h = 4. - 4. * std::f64::consts::FRAC_1_SQRT_2;
    let pieces = [[30., 12., 12.], [30., h, 12. - h], [30., 0., 4.]].iter()
        .map(|&at| flat_along(&body, at, [1.5, 1.5], None, tol).map_err(|e| format!("the rim at {at:?}: {e}")))
        .collect::<Result<Vec<_>, String>>()?;
    pieces.iter().try_fold(body.clone(), |part, piece| combined(&part, piece, Op::Cut, 0.).map_err(String::from))
}
