//! A block from the origin to (10, 10, 30), the half-round groove of radius 5 along y cut from its
//! top, its axis the line x = 5, z = 30: the groove's diameter is the top's whole width, so it
//! meets each side wall tangentially along the top edge, a knife edge. Both knife edges chamfered
//! by 3 on both faces, each distance a straight line from the edge in the plane square to it.
//!
//! The block and its groove are the same in every section square to y, so they are drawn in that
//! section and swept along y: the rectangle with the groove's half circle for its top, its two
//! knife corners chamfered by `corners::chamfer`, whose `Leg::FromEdge` is the straight chord from
//! the corner (a circle about it, met with each side's line or circle) — down the wall to z = 27,
//! and across the groove to the point 3 from the edge, x = 0.9, z = 30 − (3/10)√91. (`flat_along`
//! measures a leg from the other face's surface, which at a knife edge is not this.)
use cad_kernel::build::prism;
use cad_kernel::corners::{chamfer, Leg};
use cad_kernel::planar::{Region, Seg};
use cad_kernel::recipe::region_profile;
use cad_kernel::topo::Brep;
use std::f64::consts::PI;

const WIDTH: f64 = 10.;
const DEPTH: f64 = 10.;
const HEIGHT: f64 = 30.;
const LEG: f64 = 3.;

// the section's steps, by tag
const FLOOR: u32 = 1;
const RIGHT: u32 = 2;
const GROOVE: u32 = 3;
const LEFT: u32 = 4;
const FLAT: u32 = 5;

pub fn build() -> Result<Brep, String> {
    let r = WIDTH / 2.;
    // the section in (x, z), anticlockwise: the floor, up the right wall, back over the groove
    // (clockwise about its axis, down through its bottom at z = 25) and down the left wall
    let section = Region::plain(vec![vec![
        Seg::Line { a: [0., 0.], b: [WIDTH, 0.] },
        Seg::Line { a: [WIDTH, 0.], b: [WIDTH, HEIGHT] },
        Seg::Arc { c: [r, HEIGHT], r, a0: 0., sweep: -PI },
        Seg::Line { a: [0., HEIGHT], b: [0., 0.] },
    ]]).tagged(&|_, k| [FLOOR, RIGHT, GROOVE, LEFT][k]);
    let cut = chamfer(&section, &[LEFT, RIGHT], &[GROOVE], [Leg::FromEdge(LEG), Leg::FromEdge(LEG)], FLAT)?;
    // the section's x along x and its second coordinate along z, so it faces −y: swept from 0 to
    // −10 along its normal, y runs from 0 to 10
    let name = |t: u32| format!("step {t}");
    let profile = region_profile(&cut, [0.; 3], [1., 0., 0.], [0., 0., 1.], &name);
    Ok(prism(&profile, -DEPTH, 0.)?)
}
