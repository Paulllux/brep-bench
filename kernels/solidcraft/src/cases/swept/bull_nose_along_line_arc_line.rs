//! A block, the box from (−10, −10, −10) to (40, 40, 0), with a groove cut into its top by a
//! bull-nose mill whose upright axis runs along x from (0, 0) to (20, 0), a quarter turn about the
//! vertical line through (20, 10) to (30, 10), and along y to (30, 30). The mill is a cylinder of
//! radius 2 from z = −1.5 to z = 5, its bottom corner rounded to radius 0.5.
//!
//! Built with solidcore-ops' sweep of a solid along a curve (`swept_volume_along_curve`), which
//! carries an upright solid of revolution along a level path without turning it; the mill being
//! one, that fills what carrying it rigidly round the arc does. The block less everything the mill
//! passes through.
use crate::bench::{arc, cut, line};
use crate::Refusal;
use solidcore_ops::sweep::revolve;
use solidcore_ops::swept_volume::swept_volume_along_curve;
use solidcore_ops::{make_box, Body};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The mill about the z axis: its half section in the plane y = 0 revolved.
pub fn mill() -> Result<Body, Refusal> {
    let section = [
        line([0.0, 0.0, -1.5], [1.5, 0.0, -1.5]),
        // the rounded corner, from its lowest point round to its outermost
        arc([1.5, 0.0, -1.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], 0.5, 0.0, FRAC_PI_2),
        line([2.0, 0.0, -1.0], [2.0, 0.0, 5.0]),
        line([2.0, 0.0, 5.0], [0.0, 0.0, 5.0]),
        line([0.0, 0.0, 5.0], [0.0, 0.0, -1.5]),
    ];
    Ok(revolve(&section, [0.0; 3], [0.0, 0.0, 1.0], TAU, true)?)
}

pub fn build() -> Result<Body, Refusal> {
    let block = make_box([-10.0, -10.0, -10.0], [50.0, 50.0, 10.0])?;
    let path = [
        line([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]),
        // a quarter turn about +z, from −y toward +x of (20, 10)
        arc([20.0, 10.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0], 10.0, 0.0, FRAC_PI_2),
        line([30.0, 10.0, 0.0], [30.0, 30.0, 0.0]),
    ];
    cut(block, swept_volume_along_curve(&mill()?, &path)?)
}
