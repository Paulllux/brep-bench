//! A plate, the box from (0, −`width`/2, 0) to (`length`, `width`/2, `thickness`), with a slot
//! punched through it by a drum of radius `radius` and `span` long about a line along x, `rounded`
//! of its ends (the one at +x first) rounded to `radius` − `flat` about a flat of radius `flat`,
//! slid without turning along (0, sin `tilt`, cos `tilt`), the middle of its axis passing through
//! the plate's middle, from where its axis is 2.5 `radius` below the plate to where it is
//! 3.5 `radius` above it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not
//! given (`swept/drum-pushed-through-plate`).
//!
//! The drum is the kernel's revolve of its half meridian about its axis: the rectangle from the
//! axis out to `radius`, each rounded end's outer corner a quarter circle of radius
//! `radius` − `flat`. Then the plate less solidcore-ops' `swept_volume` of it under the slide.
use crate::bench::{arc, cut, line};
use crate::params::param;
use crate::Refusal;
use solidcore_ops::sweep::revolve;
use solidcore_ops::swept_volume::{swept_volume, Motion};
use solidcore_ops::{make_box, Body};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub fn build() -> Result<Body, Refusal> {
    let (length, width, thickness) = (param("length", 20.0), param("width", 10.0), param("thickness", 4.0));
    let (tilt, radius) = (param("tilt", 0.0).to_radians(), param("radius", 2.0));
    let (rounded, flat, span) = (param("rounded", 0.0).round(), param("flat", 0.0), param("span", 8.0));
    let push = [0.0, tilt.sin(), tilt.cos()];
    // the axis's middle where the drum starts, 2.5 r below the underside, and the push to where
    // it stops, 3.5 r above the top
    let start = (-2.5 * radius - thickness / 2.0) / push[2];
    let stop = (thickness / 2.0 + 3.5 * radius) / push[2];
    let (y, z) = (start * push[1], thickness / 2.0 + start * push[2]);
    let (a, b) = (length / 2.0 - span / 2.0, length / 2.0 + span / 2.0);
    let rho = radius - flat;
    let p = |x: f64, h: f64| [x, y, z + h];
    // the half meridian in the plane through the axis along +z, counter-clockwise about −y: along
    // the axis to the +x end, up it, back along the side, down the −x end
    let (lean, round) = ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0]);
    let mut section = vec![line(p(a, 0.0), p(b, 0.0))];
    let (top_from, top_to) = (if rounded >= 1.0 { b - rho } else { b }, if rounded >= 2.0 { a + rho } else { a });
    if rounded >= 1.0 {
        if flat > 0.0 {
            section.push(line(p(b, 0.0), p(b, flat)));
        }
        section.push(arc(p(b - rho, flat), lean, round, rho, 0.0, FRAC_PI_2));
    } else {
        section.push(line(p(b, 0.0), p(b, radius)));
    }
    section.push(line(p(top_from, radius), p(top_to, radius)));
    if rounded >= 2.0 {
        section.push(arc(p(a + rho, flat), lean, round, rho, FRAC_PI_2, PI));
        if flat > 0.0 {
            section.push(line(p(a, flat), p(a, 0.0)));
        }
    } else {
        section.push(line(p(a, radius), p(a, 0.0)));
    }
    let drum = revolve(&section, p(a, 0.0), [1.0, 0.0, 0.0], TAU, true)?;
    let by = push.map(|q| q * (stop - start));
    let plate = make_box([0.0, -width / 2.0, 0.0], [length, width, thickness])?;
    cut(plate, swept_volume(&drum, &Motion::Slide { by })?)
}
