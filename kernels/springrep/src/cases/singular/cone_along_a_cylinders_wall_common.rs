//! The cylinder of radius 10 about the z axis from z = 0 to 10, and the cone about the line
//! x = -10, y = 0, a line of its wall, its foot of radius 5 centred on the bottom rim at
//! (-10, 0, 0) and its apex on the top rim at (-10, 0, 10): the solid common to both.
use springrep::boolean::intersection;
use springrep::primitive::{cone, cylinder};
use springrep::topo::Brep;

use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    // the cylinder's seam on the line x = 10, y = 0, away from the cone
    let drum = cylinder(&frame([0., 0., 0.], [0., 0., 1.], [1., 0., 0.])?, 10., 10., "cylinder")
        .map_err(e)?;
    // the cone's seam on its side toward +x, through (-5, 0, 0) on its foot
    let spike = cone(&frame([-10., 0., 0.], [0., 0., 1.], [1., 0., 0.])?, 5., 0., 10., "cone")
        .map_err(e)?;
    intersection(&drum, &spike).map_err(e)
}
