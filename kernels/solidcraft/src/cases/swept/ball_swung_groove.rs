//! A block, the box from (−6, −6, −8) to (18, 18, 0), with a groove cut by a ball of radius 3 whose
//! centre swings a quarter turn about the z axis in the top face, from (12, 0, 0) to (0, 12, 0).
//!
//! Built with solidcore-ops' sweep of a solid along a curve (`swept_volume_along_curve`): the block
//! less everything the ball passes through as its centre runs along the quarter arc.
use crate::bench::{arc, cut};
use crate::Refusal;
use solidcore_ops::swept_volume::swept_volume_along_curve;
use solidcore_ops::{make_box, make_sphere, Body};
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<Body, Refusal> {
    let block = make_box([-6.0, -6.0, -8.0], [24.0, 24.0, 8.0])?;
    let ball = make_sphere([12.0, 0.0, 0.0], 3.0)?;
    let swing = arc([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 12.0, 0.0, FRAC_PI_2);
    cut(block, swept_volume_along_curve(&ball, &[swing])?)
}
