//! The frustum about the z axis from radius 30 at z = 0 to radius 10 at z = 10, its seam toward
//! +x, and the ball of radius 10 about (0, −10, 0), its poles along z and its seam toward +x: its
//! top pole (0, −10, 10) on the frustum's top rim, a quarter turn round from the frustum's seam.
//! The two united.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::solids::singular::turned;
use crate::Refusal;
use brep_kernel::{make_cone_brep, make_sphere_brep_framed, BrepSolid};
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<BrepSolid, Refusal> {
    let up = p(0.0, 0.0, 1.0);
    // the kernel's seam on an upright frustum runs along +y; a quarter turn clockwise puts it at +x
    let frustum = make_cone_brep(p(0.0, 0.0, 0.0), up, 30.0, 10.0, 10.0)?;
    let frustum = turned(&frustum, p(0.0, 0.0, 0.0), up, -FRAC_PI_2, p(0.0, 0.0, 0.0))?;
    let ball = make_sphere_brep_framed(p(0.0, -10.0, 0.0), 10.0, up, Some(p(1.0, 0.0, 0.0)))?;
    Ok(union(&frustum, &ball)?)
}
