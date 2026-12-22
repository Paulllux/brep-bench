//! The coil the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0 sweeps along two
//! right-handed turns of the screw about the z axis rising 2.5 a turn, united with the rod of
//! radius 2 whose axis runs 15 from (2.5, −6.5, 0.5) along (−1, 2.5, 1).
//!
//! On solidcore-ops, whose screw sweep takes how far its walls may lie from the true screw, here the
//! runner's `SCREW_TOLERANCE`: solidcraft-kernel's `sweep_helix` allows a ten-thousandth of the
//! pitch, 2.5e-4 here, which puts the curves where the rod crosses the coil too far off.
use crate::bench::{circle, fuse};
use crate::shared::sweep::SCREW_TOLERANCE;
use crate::Refusal;
use solidcore_ops::sweep::{extrude, screw_sweep, DraftCorner};
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    // the disk in the half-plane y = 0, x > 0, which the screw keeps in its half-plane through
    // the z axis as it turns
    let disk = circle([7.0, 0.0, 0.75], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 0.5);
    let coil = screw_sweep(&[disk], [0.0; 3], [0.0, 0.0, 1.0], 2.5, 2.0, None, SCREW_TOLERANCE)?;
    // the rod: a disk square to its axis, extruded along it; (2.5, 1, 0) is square to (−1, 2.5, 1)
    let length = 8.25f64.sqrt();
    let axis = [-1.0 / length, 2.5 / length, 1.0 / length];
    let across = [2.5 / 7.25f64.sqrt(), 1.0 / 7.25f64.sqrt(), 0.0];
    let end = circle([2.5, -6.5, 0.5], axis, across, 2.0);
    let rod = extrude(&[end], axis, 15.0, 0.0, DraftCorner::Curvature, true)?;
    fuse(coil, rod)
}
