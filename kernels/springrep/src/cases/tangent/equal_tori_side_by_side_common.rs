//! Two tori of major radius 10 and minor radius 2 in the plane z = 0, their axes upright, about
//! the origin and about (6, 0, 0): the solid common to both. Both touch the planes z = ±2 along circles that cross
//! at (3, ±√91, ±2), where the two surfaces are tangent.
use springrep::boolean::intersection;
use springrep::primitive::torus;
use springrep::topo::Brep;

use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    // each torus's seam on its side toward +x (the case places none)
    let first = torus(&frame([0., 0., 0.], [0., 0., 1.], [1., 0., 0.])?, 10., 2., "first").map_err(e)?;
    let second =
        torus(&frame([6., 0., 0.], [0., 0., 1.], [1., 0., 0.])?, 10., 2., "second").map_err(e)?;
    intersection(&first, &second).map_err(e)
}
