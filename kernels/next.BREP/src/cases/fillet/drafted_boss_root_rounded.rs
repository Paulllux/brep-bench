//! A plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on the rectangle from (−15, −10) to
//! (15, 10) with its corners rounded to 5, 12 tall, its sides drafted 5° in as they rise (each
//! corner a piece of a cone); the boss's root, four straight edges and four arcs, one tangent chain,
//! rounded to 2, each edge selected by its middle.
//!
//! The boss and the pocket its sibling cases cut are built here, and the points that pick a
//! drafted outline's rim, one edge each, in order round it.
use crate::solids::boolean::{cut, union};
use crate::solids::draft::{rounded_rectangle, walls};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{draft_faces, extrude_profile_brep, fillet_edges, make_box_brep, BrepSolid, Vec3};
use std::f64::consts::FRAC_1_SQRT_2;

const DRAFT: f64 = 5.0;
const CORNER: f64 = 5.0;

/// The rounded rectangle at `z` extruded `height` up, its sides drafted `degrees` about its floor
/// (positive leaning in as they rise).
fn drafted(z: f64, height: f64, degrees: f64) -> Result<BrepSolid, Refusal> {
    let floor = rounded_rectangle(-15.0, -10.0, 15.0, 10.0, CORNER, z)?;
    let block = extrude_profile_brep(&floor, p(0.0, 0.0, 1.0), height)?;
    let sides = walls(&block, |_| true)?;
    Ok(draft_faces(&block, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, z), degrees.to_radians())?)
}

/// The plate with the drafted boss standing on it.
pub fn boss() -> Result<BrepSolid, Refusal> {
    let plate = make_box_brep(p(-30.0, -25.0, 0.0), 60.0, 50.0, 5.0)?;
    Ok(union(&plate, &drafted(5.0, 12.0, DRAFT)?)?)
}

/// The block from (−30, −25, 0) to (30, 25, 20) less the drafted pocket from its floor at z = 8 up
/// past the top.
pub fn pocket() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-30.0, -25.0, 0.0), 60.0, 50.0, 20.0)?;
    Ok(cut(&block, &drafted(8.0, 13.0, -DRAFT)?)?)
}

/// The middles of the eight edges round the outline at height `z`, the rectangle from (−15, −10)
/// to (15, 10) moved `inset` in, its corners rounded to 5 − `inset`.
pub fn rim(z: f64, inset: f64) -> [Vec3; 8] {
    let (a, b) = (15.0 - inset, 10.0 - inset);
    let off = (CORNER - inset) * (1.0 - FRAC_1_SQRT_2);
    [p(0.0, -b, z), p(a - off, -b + off, z), p(a, 0.0, z), p(a - off, b - off, z),
     p(0.0, b, z), p(-a + off, b - off, z), p(-a, 0.0, z), p(-a + off, -b + off, z)]
}

/// How far the boss's outline has come in at its top, 12 above its foot.
pub fn top_inset() -> f64 { 12.0 * DRAFT.to_radians().tan() }

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(fillet_edges(&boss()?, &rim(5.0, 0.0), None, 2.0, false, None)?)
}
