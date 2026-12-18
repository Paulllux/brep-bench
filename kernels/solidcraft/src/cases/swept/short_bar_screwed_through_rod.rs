//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by the short
//! bar 4 ≤ x ≤ 12, −1.5 ≤ y ≤ 1.5, −1 ≤ z ≤ 1 carried along the screw about the z axis that rises
//! 6 a turn, from a turn of −90° to one of 1350°.
//!
//! Built with the kernel's sweep of a solid: solidcore-ops' `screw_cut`, the rod less everything
//! the bar passes through along the screw.
use crate::shared::solid_sweep::bar_cut;
use crate::Refusal;
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    bar_cut([4.0, -1.5, -1.0], [12.0, 1.5, 1.0], 6.0, -90.0, 1350.0)
}
