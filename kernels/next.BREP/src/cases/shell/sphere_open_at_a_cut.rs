//! The part of the ball of radius `radius` about the origin below the plane z = `height` −
//! `radius`, shelled inward to a wall `thickness` thick, open at its flat face. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`shell/sphere-open-at-a-cap`).
//!
//! The ball is cut by the plane; the opening is picked by a point inside the flat disc, off its
//! centre by a quarter of its radius along x and along y.
use crate::params::param;
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::{make_sphere_brep, split_solid_by_plane, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (radius, height, thickness) = (param("radius", 5.0), param("height", 8.0), param("thickness", 1.0));
    let (z, up) = (height - radius, p(0.0, 0.0, 1.0));
    let ball = make_sphere_brep(p(0.0, 0.0, 0.0), radius, up)?;
    let cut = split_solid_by_plane(&ball, p(0.0, 0.0, z), up)?.0;
    let disc = (height * (2.0 * radius - height)).sqrt();
    shell(&cut, &[p(disc / 4.0, disc / 4.0, z)], thickness)
}
