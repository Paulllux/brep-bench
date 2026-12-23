//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a sealed helical
//! tunnel: what the box 2.5 ≤ x ≤ 3.5, −0.5 ≤ y ≤ 0.5, 2 ≤ z ≤ 3 passes through as the screw about
//! the z axis that rises 4 a turn carries it from a turn of 0° to one of 720°.
//!
//! Built with the kernel's sweep of a solid: solidcore-ops' `screw_cut`, the rod less everything
//! the box passes through along the screw.
use crate::shared::solid_sweep::z_screw;
use crate::Refusal;
use solidcore_ops::swept_volume::screw_cut;
use solidcore_ops::{make_box, make_cylinder, Body};

pub fn build() -> Result<Body, Refusal> {
    rod(1.0)
}

/// The rod and its tunnel with every length `s` times as long.
pub fn rod(s: f64) -> Result<Body, Refusal> {
    let rod = make_cylinder([0.0; 3], 5.0 * s, 20.0 * s)?;
    let cube = make_box([2.5 * s, -0.5 * s, 2.0 * s], [s, s, s])?;
    Ok(screw_cut(&rod, &cube, &z_screw(0.0, 720.0, 4.0 * s))?)
}
