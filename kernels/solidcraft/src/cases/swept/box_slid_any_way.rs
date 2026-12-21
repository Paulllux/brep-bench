//! The solid the box from the origin to (`length`, `width`, `height`) fills as it slides without
//! turning by `distance` along the direction `lean` degrees from +z, turned `turn` degrees from +x
//! toward +y. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`swept/box-slid-aslant`: the box to (10, 6, 4) slid along (8, 5, 3)).
//!
//! Built with the kernel's sweep of a solid: solidcore-ops' `swept_volume` of the box under the
//! slide.
use crate::params::param;
use crate::Refusal;
use solidcore_ops::swept_volume::{swept_volume, Motion};
use solidcore_ops::{make_box, Body};

pub fn build() -> Result<Body, Refusal> {
    let (length, width, height) = (param("length", 10.0), param("width", 6.0), param("height", 4.0));
    let distance = param("distance", 98f64.sqrt());
    let (lean, turn) = (param("lean", 72.35936908636698).to_radians(), param("turn", 32.005383208083494).to_radians());
    let by = [distance * lean.sin() * turn.cos(), distance * lean.sin() * turn.sin(), distance * lean.cos()];
    let block = make_box([0.0; 3], [length, width, height])?;
    Ok(swept_volume(&block, &Motion::Slide { by })?)
}
