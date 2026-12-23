//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along the screw about the z axis that rises 6 a turn, from a turn of −90° to one of 1350°. The
//! bar is everything within the closed, uniform, periodic cubic B-spline on seven control points in
//! the plane y = 0, carried from y = −8 to y = 8.
//!
//! Asked of the kernel's sweep of a solid (solidcore-ops' `screw_cut`, which holds the periodic
//! curve), which refuses it by name: it takes planes, cylinders, cones, spheres and tori only, and
//! the bar's side is the spline's surface of extrusion. That meets the screw square-on at a point
//! of each of its rulings found only numerically, and a curve fitted to those here would be
//! geometry made outside the kernel.
use crate::shared::nurbs::periodic;
use crate::shared::solid_sweep::{at_turn, z_screw};
use crate::Refusal;
use solidcore_ops::sweep::{extrude, DraftCorner};
use solidcore_ops::swept_volume::screw_cut;
use solidcore_ops::{make_cylinder, Body};

/// The section's control points, in (x, z), in order round the loop.
const SECTION: [[f64; 2]; 7] =
    [[3.5, 0.0], [4.5, -1.5], [8.0, -1.5], [12.0, -1.0], [12.0, 1.0], [8.0, 1.5], [4.5, 1.5]];

pub fn build() -> Result<Body, Refusal> {
    threaded(1.0)
}

/// The threaded rod with every length `s` times as long.
pub fn threaded(s: f64) -> Result<Body, Refusal> {
    let rod = make_cylinder([0.0; 3], 5.0 * s, 20.0 * s)?;
    let section = periodic(3, &SECTION.map(|[x, z]| [x * s, -8.0 * s, z * s]))?;
    let bar = extrude(&[section], [0.0, 1.0, 0.0], 16.0 * s, 0.0, DraftCorner::Curvature, true)?;
    let (from, to, per_turn) = (-90.0, 1350.0, 6.0 * s);
    Ok(screw_cut(&rod, &at_turn(bar, from, per_turn)?, &z_screw(from, to, per_turn))?)
}
