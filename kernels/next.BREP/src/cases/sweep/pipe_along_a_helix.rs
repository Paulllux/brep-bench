//! A pipe of circular section, radius `section`, along the helix of radius `radius` about the z
//! axis that rises `pitch` a turn, starting at (`radius`, 0, 0) and turning right-handed for
//! `turns` turns (not necessarily whole), square to the path, its ends flat. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's (`sweep/helical-pipe`) where not given.
//!
//! The kernel's helical sweep, as `sweep/helical-pipe`: `sweep_profile_helix` starts its helix at
//! angle zero from the axis's own perpendicular, which for the z axis is +y, so the pipe is turned
//! a quarter turn back about z to start on +x.
use crate::params::param;
use crate::solids::p;
use crate::solids::sweep::{circle, moved, turn_z};
use crate::Refusal;
use brep_kernel::{sweep_profile_helix, BrepSolid};
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<BrepSolid, Refusal> {
    let radius = param("radius", 10.0);
    let pitch = param("pitch", 5.0);
    let turns = param("turns", 3.0);
    let section = param("section", 1.0);
    // the section is placed on the helix by the sweep; only its radius matters
    let disc = circle(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), section)?;
    let coil = sweep_profile_helix(&disc, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), radius, pitch, turns,
        None)?;
    Ok(moved(&coil, turn_z(-FRAC_PI_2, p(0.0, 0.0, 0.0))?)?)
}
