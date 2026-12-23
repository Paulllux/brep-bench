//! The half of the cylinder of radius 5 about the z axis on the side x ≥ 0, from z = 0 to z = 6, its
//! top rim rounded with a radius growing from 1 at (0, −5, 6) to 2 at (0, 5, 6), linear in the
//! distance along the rim (ops's law of a variable round), which on an arc is linear in the angle.
//! Refused by the kernel at v0.69.2, whose round with sections square to the edge fails on this rim.
use crate::bench::{arc, line};
use crate::shared::fillet::rounded_square_to_edge;
use crate::Refusal;
use solidcore_ops::sweep::{extrude, DraftCorner};
use solidcore_ops::Body;
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<Body, Refusal> {
    let (up, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let half = [arc([0.0; 3], up, x, 5.0, -FRAC_PI_2, FRAC_PI_2), line([0.0, 5.0, 0.0], [0.0, -5.0, 0.0])];
    let cylinder = extrude(&half, up, 6.0, 0.0, DraftCorner::Curvature, true)?;
    // the rim is one edge: a cylinder cut in half would have its seam's end in the middle of it
    rounded_square_to_edge(&cylinder, [5.0, 0.0, 6.0], [0.0, -5.0, 6.0], 1.0, 2.0)
}
