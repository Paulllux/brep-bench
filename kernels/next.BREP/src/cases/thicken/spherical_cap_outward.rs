//! The sheet of the cap of the sphere of radius `radius` about the origin within `half_angle`
//! (degrees) of the z axis, thickened by `thickness` away from the centre: the solid between the
//! spheres of radius `radius` and `radius` + `thickness` inside the cone about the z axis, apex at
//! the origin, through the cap's rim. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
//! where not given (`thicken/spherical-cap`).
//!
//! The sheet is the arc of the circle of radius `radius` in the xz plane from the rim, at
//! elevation 90° − `half_angle`, to the pole (0, 0, `radius`), turned a full turn about the z axis.
use crate::params::param;
use crate::solids::offset::thicken;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_arc, make_revolution, BrepSolid};
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn build() -> Result<BrepSolid, Refusal> {
    let radius = param("radius", 10.0);
    let alpha = param("half_angle", (3.0f64 / 5.0).acos().to_degrees()).to_radians();
    let thickness = param("thickness", 2.0);
    let (o, x, z) = (p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let meridian = make_arc(o, x, z, radius, FRAC_PI_2 - alpha, FRAC_PI_2)?;
    let sheet = make_revolution(o, z, &meridian, TAU)?;
    thicken(&sheet, &[], thickness, |q| q)
}
