//! A plate, the box from (0, −`width`/2, 0) to (`length`, `width`/2, `thickness`), with a slot
//! punched through it by a drum, the solid cylinder of radius `radius` about a line along x and
//! `span` long, slid without turning along (cos `lean`, sin `lean` sin `tilt`, sin `lean` cos
//! `tilt`), the middle of its axis passing through the plate's middle, from where its axis is
//! 2.5 `radius` below the plate to where it is 3.5 `radius` above it. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`swept/drum-pushed-through-plate`).
//!
//! Built with the kernel's sweep of a solid: the plate less solidcore-ops' `swept_volume` of the
//! drum (the kernel's cylinder, laid along x) under the slide.
use crate::bench::{cut, rotated, translated};
use crate::params::param;
use crate::Refusal;
use solidcore_ops::swept_volume::{swept_volume, Motion};
use solidcore_ops::{make_box, make_cylinder, Body};

pub fn build() -> Result<Body, Refusal> {
    let (length, width, thickness) = (param("length", 20.0), param("width", 10.0), param("thickness", 4.0));
    let (tilt, radius) = (param("tilt", 0.0).to_radians(), param("radius", 2.0));
    let (lean, span) = (param("lean", 90.0).to_radians(), param("span", 8.0));
    let push = [lean.cos(), lean.sin() * tilt.sin(), lean.sin() * tilt.cos()];
    // how far along the push the axis's middle is from the plate's middle where the drum starts
    // (its axis 2.5 r below the underside) and where it stops (3.5 r above the top)
    let start = (-2.5 * radius - thickness / 2.0) / push[2];
    let stop = (thickness / 2.0 + 3.5 * radius) / push[2];
    let at = |t: f64, x: f64| [length / 2.0 + x + t * push[0], t * push[1], thickness / 2.0 + t * push[2]];
    // the kernel's cylinder stands on the z axis; a quarter turn about y lays it along +x
    let drum = rotated(make_cylinder([0.0; 3], radius, span)?, [0.0; 3], [0.0, 1.0, 0.0], 90.0)?;
    let drum = translated(drum, at(start, -span / 2.0))?;
    let by = push.map(|p| p * (stop - start));
    let plate = make_box([0.0, -width / 2.0, 0.0], [length, width, thickness])?;
    cut(plate, swept_volume(&drum, &Motion::Slide { by })?)
}
