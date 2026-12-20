//! A plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on the rectangle from (−15, −10) to
//! (15, 10) with its corners rounded to 5, 12 tall, its sides drafted 5° in as they rise (each
//! corner a piece of a cone); the boss's root, four straight edges and four arcs, one tangent chain,
//! rounded to 2: a cylinder along each side and a piece of a torus round each cone.
//!
//! The boss and the pocket its sibling cases cut are built here, and the points that pick a
//! drafted outline's rim, one edge each, in order round it.
use crate::sketch::{block, rolled, rounded_rectangle};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::drafted;
use cad_kernel::geom::V;
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_1_SQRT_2;

const DRAFT: f64 = 5.;
const CORNER: f64 = 5.;

/// The plate with the drafted boss standing on it.
pub fn boss() -> Result<Brep, String> {
    let stem = drafted(&rounded_rectangle([-15., -10.], [15., 10.], CORNER, 5.), 0., 12., DRAFT.to_radians())?;
    Ok(combined(&block([-30., -25., 0.], [30., 25., 5.])?, &stem, Op::Union, 0.)?)
}

/// The block from (−30, −25, 0) to (30, 25, 20) less the pocket whose floor, at z = 8, is the
/// rectangle from (−15, −10) to (15, 10) with its corners rounded to 5, its walls leaning 5° out
/// as they rise past the top.
pub fn pocket() -> Result<Brep, String> {
    let cutter = drafted(&rounded_rectangle([-15., -10.], [15., 10.], CORNER, 8.), 0., 13., -DRAFT.to_radians())?;
    Ok(combined(&block([-30., -25., 0.], [30., 25., 20.])?, &cutter, Op::Cut, 0.)?)
}

/// The middles of the eight edges round the outline at height `z`, the rectangle from (−15, −10)
/// to (15, 10) moved `inset` in, its corners rounded to 5 − `inset`: the sides' at their middles,
/// the quarter circles' halfway round.
pub fn rim(z: f64, inset: f64) -> [V; 8] {
    let (a, b) = (15. - inset, 10. - inset);
    let off = (CORNER - inset) * (1. - FRAC_1_SQRT_2);
    [[0., -b, z], [a - off, -b + off, z], [a, 0., z], [a - off, b - off, z],
     [0., b, z], [-a + off, b - off, z], [-a, 0., z], [-a + off, -b + off, z]]
}

/// How far the boss's outline has come in at its top, 12 above its foot.
pub fn top_inset() -> f64 { 12. * DRAFT.to_radians().tan() }

pub fn build() -> Result<Brep, String> {
    rolled(&boss()?, &rim(5., 0.), 2.)
}
