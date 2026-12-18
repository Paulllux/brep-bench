//! The ball of radius 10 about the origin and the cylinder of radius 5 about the line x = 0, y = 5
//! from z = -12 to 12, which touches the sphere from inside at (0, 10, 0) and meets it in Viviani's
//! curve through the ball's poles at (0, 0, ±10): the part common to both.
use springrep::boolean::intersection;
use springrep::primitive::sphere;
use springrep::topo::Brep;

use crate::shared::tangent::rod;
use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    // the ball's poles on the z axis and its seam through (10, 0, 0), on the curve, as the case asks
    let ball = sphere(&frame([0., 0., 0.], [0., 0., 1.], [1., 0., 0.])?, 10., "ball").map_err(e)?;
    // the cylinder's seam on the line x = 0, y = 0, away from (0, 10, 0)
    let bore = rod([0., 5., -12.], [0., 0., 1.], [0., -1., 0.], 5., 24., "cylinder")?;
    intersection(&ball, &bore).map_err(e)
}
