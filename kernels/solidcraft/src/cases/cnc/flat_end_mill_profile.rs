//! A plate, the box from (0, 0, −15) to (120, 90, 0), with a groove milled round a cross by a flat
//! end mill of radius 3, 20 long, upright: plunged at (60, 10) and run anticlockwise round the
//! cross's outline (every corner rounded to 6) at z = −3, −6 and −9, then risen.
//!
//! Built with solidcore-ops' sweep of a solid along a tool path (`swept_volume_along`): the plate
//! less everything the mill passes through along the whole program, its straight moves and its
//! arcs, the mill never turning.
use crate::bench::cut;
use crate::Refusal;
use solidcore_ops::swept_volume::{swept_volume_along, PathPiece};
use solidcore_ops::{make_box, make_cylinder, Body};
use std::f64::consts::FRAC_PI_2;

/// The cross, its corners anticlockwise from (45, 10).
const CROSS: [[f64; 2]; 12] = [
    [45.0, 10.0], [75.0, 10.0], [75.0, 30.0], [100.0, 30.0], [100.0, 60.0], [75.0, 60.0],
    [75.0, 80.0], [45.0, 80.0], [45.0, 60.0], [20.0, 60.0], [20.0, 30.0], [45.0, 30.0],
];

/// One lap round the polygon `corners` (anticlockwise), every corner rounded to `radius` by an
/// arc tangent to both its sides (anticlockwise round an outside corner, clockwise round an
/// inside one): from the middle of the first side round and back to it.
pub fn rounded_lap(corners: &[[f64; 2]], radius: f64) -> Vec<PathPiece> {
    let n = corners.len();
    let dir = |k: usize| {
        let ([ax, ay], [bx, by]) = (corners[k % n], corners[(k + 1) % n]);
        let l = (bx - ax).hypot(by - ay);
        [(bx - ax) / l, (by - ay) / l]
    };
    let line = |a: [f64; 2], b: [f64; 2]| PathPiece::Line { by: [b[0] - a[0], b[1] - a[1], 0.0] };
    let middle = [(corners[0][0] + corners[1][0]) / 2.0, (corners[0][1] + corners[1][1]) / 2.0];
    let mut lap = Vec::new();
    let mut from = middle;
    for k in 1..=n {
        let (c, a, b) = (corners[k % n], dir(k - 1), dir(k));
        // a left turn's arc is about the point `radius` to the left of both sides, a right
        // turn's to their right
        let side = (a[0] * b[1] - a[1] * b[0]).signum();
        let leave = [c[0] - a[0] * radius, c[1] - a[1] * radius];
        lap.push(line(from, leave));
        lap.push(PathPiece::Arc {
            center: [leave[0] - a[1] * radius * side, leave[1] + a[0] * radius * side, 0.0],
            axis: [0.0, 0.0, side],
            angle: FRAC_PI_2,
        });
        from = [c[0] + b[0] * radius, c[1] + b[1] * radius];
    }
    lap.push(line(from, middle));
    lap
}

pub fn build() -> Result<Body, Refusal> {
    let plate = make_box([0.0, 0.0, -15.0], [120.0, 90.0, 15.0])?;
    // the mill where the program starts, its tip at (60, 10, 5)
    let mill = make_cylinder([60.0, 10.0, 5.0], 3.0, 20.0)?;
    let upright = |by: f64| PathPiece::Line { by: [0.0, 0.0, by] };
    let lap = rounded_lap(&CROSS, 6.0);
    // plunged to z = −3, −6 and −9 with a lap at each, then risen to z = 5
    let mut path = Vec::new();
    for plunge in [-8.0, -3.0, -3.0] {
        path.push(upright(plunge));
        path.extend_from_slice(&lap);
    }
    path.push(upright(14.0));
    cut(plate, swept_volume_along(&mill, &path)?)
}
