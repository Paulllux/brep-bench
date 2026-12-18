//! The frustum about the z axis from radius 30 at z = 0 to radius 10 at z = 10, and the ball of
//! radius 10 about (0, -10, 0) on its foot, its top pole at (0, -10, 10) on the frustum's top rim:
//! the two united. The seams stay toward +x, a quarter turn round from the ball.
use springrep::boolean::union;
use springrep::primitive::{cone, sphere};
use springrep::topo::Brep;

use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    // the frustum's seam on its side toward +x
    let frustum = cone(&frame([0., 0., 0.], [0., 0., 1.], [1., 0., 0.])?, 30., 10., 10., "frustum")
        .map_err(e)?;
    // the ball's poles on the vertical through its centre, its seam on its side toward +x, along
    // the frustum's top rim
    let ball = sphere(&frame([0., -10., 0.], [0., 0., 1.], [1., 0., 0.])?, 10., "ball").map_err(e)?;
    union(&frustum, &ball).map_err(e)
}
