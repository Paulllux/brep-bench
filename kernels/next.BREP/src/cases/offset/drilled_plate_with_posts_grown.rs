//! The plate `length` × `width` × `thickness` from (−length/2, −width/2, 0), with a row of
//! `bores` + `posts` round features of radius `radius` along y = 0, `pitch` apart and centred on
//! the plate: the first `bores` (lowest x) holes drilled through along z, the other `posts` posts
//! standing on the top from z = `thickness` to `thickness` + `rise`, one with the plate. The whole
//! grown by `growth` to its parallel body. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`offset/drilled-plate-grown`).
//!
//! Each hole is cut by a cylinder running a thickness past both faces; each post is a cylinder
//! from the top face up, united with the plate.
use crate::params::param;
use crate::solids::offset::{parallel, subtract, union};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, thickness) = (param("length", 20.0), param("width", 20.0), param("thickness", 4.0));
    let bores = param("bores", 1.0).round() as usize;
    let posts = param("posts", 0.0).round() as usize;
    let radius = param("radius", 3.0);
    let growth = param("growth", 1.0);
    let pitch = param("pitch", 12.0);
    let rise = param("rise", 2.0);
    let n = bores + posts;
    let z = p(0.0, 0.0, 1.0);
    let mut solid = make_box_brep(p(-length / 2.0, -width / 2.0, 0.0), length, width, thickness)?;
    for k in 0..n {
        let x = (k as f64 - (n as f64 - 1.0) / 2.0) * pitch;
        solid = if k < bores {
            let drill = make_cylinder_brep(p(x, 0.0, -thickness), z, radius, 3.0 * thickness)?;
            subtract(&solid, &drill)?
        } else {
            let post = make_cylinder_brep(p(x, 0.0, thickness), z, radius, rise)?;
            union(&solid, &post)?
        };
    }
    Ok(parallel(&solid, growth)?)
}
