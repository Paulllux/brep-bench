//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a thread cut
//! partway up it by the bar 4 ≤ x ≤ 12, −8 ≤ y ≤ 8, −1 ≤ z ≤ 1, carried along the screw about the
//! z axis that rises 6 a turn from a turn of −90° to one of 900°, then slid along −x by 3, straight
//! out of its groove.
//!
//! Built with the kernel's sweep of a solid: solidcore-ops' `screw_cut` for the screw, then the
//! rod less `swept_volume` of the bar where the screw stops, slid by (−3, 0, 0).
use crate::bench::cut;
use crate::shared::solid_sweep::{at_turn, bar_cut};
use crate::Refusal;
use solidcore_ops::swept_volume::{swept_volume, Motion};
use solidcore_ops::{make_box, Body};

pub fn build() -> Result<Body, Refusal> {
    let threaded = bar_cut([4.0, -8.0, -1.0], [12.0, 8.0, 1.0], 6.0, -90.0, 900.0)?;
    let stopped = at_turn(make_box([4.0, -8.0, -1.0], [8.0, 16.0, 2.0])?, 900.0, 6.0)?;
    cut(threaded, swept_volume(&stopped, &Motion::Slide { by: [-3.0, 0.0, 0.0] })?)
}
