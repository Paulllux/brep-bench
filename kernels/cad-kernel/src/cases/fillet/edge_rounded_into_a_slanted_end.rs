//! The box from the origin to (40, 20, 12), its end at x = 40 cut aslant by the plane
//! x = 40 − y tan 20° − z tan 15°; the edge along x where its front y = 0 meets its top z = 12
//! rounded to 3, the round running out on the slanted end in a quarter ellipse.
//!
//! The slanted block is built here for its sibling, the edge chamfered.
use crate::sketch::{block, named, rolled};
use cad_kernel::build::kept;
use cad_kernel::topo::Brep;

/// The box with its end cut aslant, its faces named apart.
pub fn slanted() -> Result<Brep, String> {
    let (tg, tb) = (20f64.to_radians().tan(), 15f64.to_radians().tan());
    let n = (1. + tg * tg + tb * tb).sqrt();
    // kept on the side its unit normal points to: back toward the box, off the end
    Ok(named(kept(&block([0., 0., 0.], [40., 20., 12.])?, [40., 0., 0.], [-1. / n, -tg / n, -tb / n], 0.)?))
}

pub fn build() -> Result<Brep, String> {
    rolled(&slanted()?, &[[15., 0., 12.]], 3.)
}
