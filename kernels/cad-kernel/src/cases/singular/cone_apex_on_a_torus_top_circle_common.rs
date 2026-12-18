//! A torus about the z axis of major radius 30 and minor radius 10, and a cone on the line
//! x = 0, z = 10, its base of radius 10 at y = 10 and its apex at (0, 30, 10), on the torus's top
//! circle: the solid common to both.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{cone, torus};
use cad_kernel::topo::Brep;

const MAJOR: f64 = 30.;
const MINOR: f64 = 10.;
const CONE_RADIUS: f64 = 10.;
const CONE_HEIGHT: f64 = 20.;

pub fn build() -> Result<Brep, String> {
    let ring = torus([0., 0., 0.], [0., 0., 1.], MAJOR, MINOR)?;
    // the cone's base at y = 10, its apex CONE_HEIGHT further along +y, on the top circle
    let spike = cone([0., MAJOR - CONE_HEIGHT, MINOR], [0., 1., 0.], CONE_RADIUS, 0., CONE_HEIGHT)?;
    Ok(combined(&ring, &spike, Op::Common, 0.)?)
}
