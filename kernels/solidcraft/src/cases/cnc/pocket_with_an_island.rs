//! A plate, the box from (0, 0, −20) to (160, 110, 0), machined by a 2.5-axis program of three
//! upright tools. A flat end mill of radius 5, 30 long, clears a pocket round an island at z = −4,
//! −8 and −12: raster passes along y = 26, 30, …, 82 across the region its tip keeps to (inside the
//! wall path, the rectangle from (25, 25) to (135, 85) rounded to 7, and outside the island path,
//! the circle of radius 20 about (60, 55)), then a lap round each path. A flat end mill of radius 3
//! bores the island's top in two circles of radius 6, at z = −3 and −6. A drill of radius 4 with a
//! 90° point pecks four holes, its tip down to z = −14.
//!
//! Built with solidcore-ops' sweep of a solid along a tool path (`swept_volume_along`): each raster
//! pass, lap and plunge swept, united, and cut from the plate. An island or bore circle is two half
//! turns, since the kernel sweeps a turn short of a whole one. The moves at z = 5 are above the
//! plate and cut nothing. A plunge or a rise cuts only what the mill, standing where the pass
//! starts or ends, does; the bore's way back is its way out; and each peck of a hole lies within
//! the deepest.
use crate::bench::{cut, polygon};
use crate::cases::cnc::flat_end_mill_profile::rounded_lap;
use crate::Refusal;
use solidcore_ops::boolean::union_all;
use solidcore_ops::sweep::revolve;
use solidcore_ops::swept_volume::{swept_volume_along, PathPiece};
use solidcore_ops::{make_box, make_cylinder, Body};
use std::f64::consts::{PI, TAU};

/// Where the line at `y` crosses the region the pocketing mill's tip keeps to: inside the wall
/// path and outside the island path.
fn intervals(y: f64) -> Vec<(f64, f64)> {
    // the wall path's rounded corners, about (32, 32), (128, 32), (128, 78) and (32, 78)
    let off = if y < 32.0 { 32.0 - y } else if y > 78.0 { y - 78.0 } else { 0.0 };
    let left = 32.0 - (49.0 - off * off).sqrt();
    let right = 160.0 - left;
    let dy = (y - 55.0).abs();
    if dy < 20.0 {
        let half = (400.0 - dy * dy).sqrt();
        vec![(left, 60.0 - half), (60.0 + half, right)]
    } else {
        vec![(left, right)]
    }
}

/// Half a turn about the upright line through (60, 55): anticlockwise for `side` 1, clockwise
/// for −1.
fn half_turn(side: f64) -> PathPiece {
    PathPiece::Arc { center: [60.0, 55.0, 0.0], axis: [0.0, 0.0, side], angle: PI }
}

pub fn build() -> Result<Body, Refusal> {
    let plate = make_box([0.0, 0.0, -20.0], [160.0, 110.0, 20.0])?;
    // an upright flat end mill of radius `r`, 30 long, its tip at (x, y, z)
    let mill = |x: f64, y: f64, z: f64, r: f64| make_cylinder([x, y, z], r, 30.0);
    let along_x = |by: f64| PathPiece::Line { by: [by, 0.0, 0.0] };
    let mut swept = Vec::new();
    // the pocket: at each depth the raster passes, the lap round the wall path and the lap round
    // the island path
    let wall = rounded_lap(&[[25.0, 25.0], [135.0, 25.0], [135.0, 85.0], [25.0, 85.0]], 7.0);
    for z in [-4.0, -8.0, -12.0] {
        for k in 0..15 {
            let y = 26.0 + 4.0 * k as f64;
            for (a, b) in intervals(y) {
                swept.push(swept_volume_along(&mill(a, y, z, 5.0)?, &[along_x(b - a)])?);
            }
        }
        swept.push(swept_volume_along(&mill(80.0, 25.0, z, 5.0)?, &wall)?);
        swept.push(swept_volume_along(&mill(80.0, 55.0, z, 5.0)?, &[half_turn(-1.0), half_turn(-1.0)])?);
    }
    // the bore: at each depth out from the centre to radius 6 and a circle about it
    for z in [-3.0, -6.0] {
        let path = [along_x(6.0), half_turn(1.0), half_turn(1.0)];
        swept.push(swept_volume_along(&mill(60.0, 55.0, z, 3.0)?, &path)?);
    }
    // the holes: the drill, its tip at z = 5, plunged to z = −14
    for (x, y) in [(8.0, 8.0), (152.0, 8.0), (152.0, 102.0), (8.0, 102.0)] {
        let half = polygon(&[[x, y, 5.0], [x + 4.0, y, 9.0], [x + 4.0, y, 35.0], [x, y, 35.0]]);
        let drill = revolve(&half, [x, y, 0.0], [0.0, 0.0, 1.0], TAU, true)?;
        swept.push(swept_volume_along(&drill, &[PathPiece::Line { by: [0.0, 0.0, -19.0] }])?);
    }
    cut(plate, union_all(swept)?)
}
