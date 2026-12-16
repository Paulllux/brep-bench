//! The lower half of an enclosure: the block from (−40, −25, 0) to (40, 25, 25), its four vertical
//! edges rounded to radius 6, shelled inward to a wall 2 thick, open at its top; a round post of
//! radius 4 about each of the vertical lines through (±34, ±19), the axes of the cavity's corners,
//! from the floor z = 2 up to z = 20, united with it; and in each post a blind hole of radius 1.5
//! about its axis, from the post's top down to the flat bottom z = 10.
use crate::sketch::{faces_through, rounded_plate};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

const UP: [f64; 3] = [0., 0., 1.];
const HEIGHT: f64 = 25.;
const WALL: f64 = 2.;
const POST: f64 = 4.;
const POST_TOP: f64 = 20.;
const HOLE: f64 = 1.5;
const HOLE_BOTTOM: f64 = 10.;

pub fn build() -> Result<Brep, String> {
    let block = rounded_plate([-40., -25.], [40., 25.], 6., HEIGHT)?;
    let open = faces_through(&block, &[[0., 0., HEIGHT]])?;
    // each face moved 2 inward: the sides to the cavity's walls, the rounds to radius 4 about the
    // same axes, the floor to z = 2
    let mut part = shelled(&block, &open, WALL, Side::In, Join::Round)?;
    let axes = [[34., 19.], [-34., 19.], [-34., -19.], [34., -19.]];
    // each post stands on the floor, a quarter of its side lying on the cavity's round in its
    // corner, so that quarter goes into the wall and the rest leaves the walls along the lines where
    // they are tangent to it
    for [x, y] in axes {
        let post = prism(&disc([x, y, WALL], UP, POST), 0., POST_TOP - WALL)?;
        part = combined(&part, &post, Op::Union, 0.)?;
    }
    // each hole's drill runs from its flat bottom past the post's top
    for [x, y] in axes {
        let drill = prism(&disc([x, y, HOLE_BOTTOM], UP, HOLE), 0., POST_TOP - HOLE_BOTTOM + 1.)?;
        part = combined(&part, &drill, Op::Cut, 0.)?;
    }
    Ok(part)
}
