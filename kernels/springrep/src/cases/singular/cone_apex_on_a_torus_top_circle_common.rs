//! The torus about the z axis of major radius 30 and minor radius 10, and the cone about the line
//! x = 0, z = 10, its foot of radius 10 in the plane y = 10 and its apex at (0, 30, 10), on the
//! torus's top circle: the solid common to both.
use springrep::boolean::intersection;
use springrep::primitive::{cone, torus};
use springrep::topo::Brep;

use crate::shared::{at, e, frame};

pub fn build() -> Result<Brep, String> {
    let ring = torus(&at([0., 0., 0.]), 30., 10., "torus").map_err(e)?;
    // the apex (radius 0) 20 along +y from the foot; the cone's seam on its top line, toward +z,
    // clear of the torus (the case places none)
    let spike = cone(&frame([0., 10., 10.], [0., 1., 0.], [0., 0., 1.])?, 10., 0., 20., "cone")
        .map_err(e)?;
    intersection(&ring, &spike).map_err(e)
}
