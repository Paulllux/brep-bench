//! A hopper lofted from the square 40 by 40 centred on the z axis at z = 0 to the rectangle 30 in x
//! by 10 in y centred on it at z = 30, each corner joined to the corner facing it by a straight
//! line; shelled inward to a wall 2 thick, open at both ends, the moved walls meeting one another
//! along sharp edges.
//!
//! cad-kernel's shell (`offset::shelled`) sweeps each plane wall along its normal as the prism of
//! its own outline, and does not run it on across an opening: the hopper's walls lean in, so each
//! moved wall reaches past the top opening's plane, and the wedge of wall between the face's edge
//! there and the plane is left out (the shell comes out 0.8% light). So the cavity is built as the
//! kernel's inward offset of the hopper carried on past both openings (`offset::shrunk`, sharp: each
//! wall moved 2 inward, a plane again, and the ends moved 2 in, still beyond the openings) and cut
//! from the hopper.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::hull;
use cad_kernel::geom::V;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;

const HEIGHT: f64 = 30.;
const WALL: f64 = 2.;

/// The loft's section at height z: the rectangle |x| ≤ 20 − z/6, |y| ≤ 20 − z/2, its corners.
fn section(z: f64) -> [V; 4] {
    let (a, b) = (20. - z / 6., 20. - z / 2.);
    [[a, b, z], [-a, b, z], [-a, -b, z], [a, -b, z]]
}

/// The loft between the sections at `z0` and `z1`: its walls are the planes through each pair of
/// facing corners' lines, so it is the convex hull of its eight corners, a solid of plane faces,
/// exactly.
fn hopper(z0: f64, z1: f64) -> Result<Brep, String> {
    let corners: Vec<V> = section(z0).into_iter().chain(section(z1)).collect();
    Ok(hull(&corners)?)
}

pub fn build() -> Result<Brep, String> {
    let body = hopper(0., HEIGHT)?;
    // the hopper carried on 2·WALL past both ends along its own walls, then moved WALL inward: its
    // ends stay WALL past the openings, so the cavity runs right through
    let past = 2. * WALL;
    let cavity = shrunk(&hopper(-past, HEIGHT + past)?, WALL, Join::Sharp)?;
    Ok(combined(&body, &cavity, Op::Cut, 0.)?)
}
