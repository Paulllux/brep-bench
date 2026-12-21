//! The cap of the sphere of radius `radius` about the origin within `half_angle` (degrees) of the
//! z axis, a sheet of one face bounded by its rim circle, thickened by `thickness` away from the
//! center. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`thicken/spherical-cap`: cos α = 3/5).
use crate::bench::arc;
use crate::params::param;
use crate::shared::thicken::thickened;
use crate::Refusal;
use solidcore_ops::sweep::revolve;
use solidcore_ops::Body;
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn build() -> Result<Body, Refusal> {
    let radius = param("radius", 10.0);
    let alpha = param("half_angle", 0.6f64.acos().to_degrees()).to_radians();
    let thickness = param("thickness", 2.0);
    // the meridian from the rim up to the pole: about −y, angle 0 along +x, so the rim is at
    // π/2 − α (below the xy plane past a hemisphere)
    let meridian = arc([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], radius, FRAC_PI_2 - alpha, FRAC_PI_2);
    let sheet = revolve(&[meridian], [0.0; 3], [0.0, 0.0, 1.0], TAU, false)?;
    // the turned face's normal points away from the center
    thickened(sheet, thickness, false)
}
