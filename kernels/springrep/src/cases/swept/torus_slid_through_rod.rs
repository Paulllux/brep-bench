//! The rod of radius 5 about the z axis from z = 0 to z = 20 less everything a wheel passes
//! through as it slides along z from center (11.5, 0, −9) to (11.5, 0, 29): the torus with its
//! axis along y, its tube's centers 6 from it and its tube of radius 2.
use springrep::boolean::difference;
use springrep::math::{Frame, Vec3};
use springrep::primitive::torus;
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::swept::{rod, v3};

pub fn build() -> Result<Brep, String> {
    let axis = Frame::from_axis(v3(11.5, 0.0, -9.0), Vec3::Y).map_err(e)?;
    let wheel = torus(&axis, 6.0, 2.0, "wheel").map_err(e)?;
    let groove = solid(&wheel, &Motion::Slide(Vec3::Z * 38.0), "groove").map_err(e)?;
    difference(&rod()?, &groove).map_err(e)
}
