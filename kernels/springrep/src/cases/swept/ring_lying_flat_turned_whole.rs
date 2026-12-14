//! The solid a ring fills as it turns a whole turn about the z axis: the torus about the upright
//! line through (8, 0), its tube's centers on the circle of radius 3 in the plane z = 0, its tube
//! of radius 1.
use std::f64::consts::TAU;

use springrep::math::{Frame, Vec3};
use springrep::primitive::torus;
use springrep::sweep::solid;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::swept::{turning, v3};

pub fn build() -> Result<Brep, String> {
    // Place the torus seam along +y, away from the radial extremes of the sweep.
    let axis = Frame::new(v3(8.0, 0.0, 0.0), Vec3::Z, Vec3::Y).map_err(e)?;
    let ring = torus(&axis, 3.0, 1.0, "ring").map_err(e)?;
    solid(&ring, &turning(0.0, TAU), "swept").map_err(e)
}
