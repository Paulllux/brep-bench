//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by the bar
//! 4.5 ≤ x ≤ 12, −8 ≤ y ≤ 8, −0.45 ≤ z ≤ 0.45 carried along the screw about the z axis that
//! rises 1 a turn, from a turn of −180° to one of 7380°, so fine that the groove's turns meet.
//!
//! Built with the kernel's sweep of a solid: solidcore-ops' `screw_cut`, the rod less everything
//! the bar passes through along the screw.
use crate::shared::solid_sweep::bar_cut;
use crate::Refusal;
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    bar_cut([4.5, -8.0, -0.45], [12.0, 8.0, 0.45], 1.0, -180.0, 7380.0)
}
