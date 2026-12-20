//! A plate, the box from (0, −`width`/2, 0) to (`length`, `width`/2, `thickness`), less everything
//! a drum passes through as it slides without turning along (0, sin `tilt`, cos `tilt`): the drum
//! of radius `radius` and length `span` with its axis along x, `rounded` of its ends (the one at +x
//! first) rounded to `radius` − `flat` about a flat disk of radius `flat`, the middle of its axis
//! on the line through (`length`/2, 0, `thickness`/2) along the push, from where its axis is
//! 2.5 · `radius` below the plate to where it is 3.5 · `radius` above it. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's (`swept/drum-pushed-through-plate`) where not given.
//!
//! Through the kernel's whole sweep of a solid (`sweep_solid`): the drum, a solid of revolution
//! about its axis whose meridian is the rectangle out to `radius` along `span` with the outer
//! corner of each rounded end rounded by a quarter circle, slid along the push, and cut from the
//! plate.
use crate::params::param;
use crate::solids::p;
use crate::solids::swept::{less_all, revolved_tool, slide_by, Piece};
use crate::Refusal;
use brep_kernel::{make_box_brep, sweep_solid, BrepSolid};
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<BrepSolid, Refusal> {
    let length = param("length", 20.0);
    let width = param("width", 10.0);
    let thickness = param("thickness", 4.0);
    let tilt = param("tilt", 0.0).to_radians();
    let radius = param("radius", 2.0);
    let rounded = param("rounded", 0.0).round() as i64;
    let flat = param("flat", 0.0);
    let span = param("span", 8.0);
    let d = p(0.0, tilt.sin(), tilt.cos());
    // the push's parameters at which the axis is 2.5 r below the underside and 3.5 r above the top
    let middle = p(length / 2.0, 0.0, thickness / 2.0);
    let from = (-2.5 * radius - thickness / 2.0) / d.z;
    let to = (thickness + 3.5 * radius - thickness / 2.0) / d.z;
    let start = middle.add(d.scale(from)).sub(p(span / 2.0, 0.0, 0.0));

    // The meridian in (distance from the axis, place along it from the −x end), round from the
    // axis at the −x end, out along that end, along the side and back in along the +x end.
    let rho = radius - flat;
    let (round_low, round_high) = (rounded >= 2, rounded >= 1);
    let mut meridian = Vec::new();
    if round_low {
        if flat > 0.0 {
            meridian.push(Piece::Line { from: [0.0, 0.0], to: [flat, 0.0] });
        }
        meridian.push(Piece::Arc { centre: [flat, rho], radius: rho, start: -FRAC_PI_2, end: 0.0 });
    } else {
        meridian.push(Piece::Line { from: [0.0, 0.0], to: [radius, 0.0] });
    }
    let side_from = if round_low { rho } else { 0.0 };
    let side_to = if round_high { span - rho } else { span };
    meridian.push(Piece::Line { from: [radius, side_from], to: [radius, side_to] });
    if round_high {
        meridian.push(Piece::Arc { centre: [flat, span - rho], radius: rho, start: 0.0, end: FRAC_PI_2 });
        if flat > 0.0 {
            meridian.push(Piece::Line { from: [flat, span], to: [0.0, span] });
        }
    } else {
        meridian.push(Piece::Line { from: [radius, span], to: [0.0, span] });
    }
    meridian.push(Piece::Line { from: [0.0, span], to: [0.0, 0.0] });

    let plate = make_box_brep(p(0.0, -width / 2.0, 0.0), length, width, thickness)?;
    let drum = revolved_tool(start, p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0), &meridian);
    less_all(plate, vec![sweep_solid(&drum, &slide_by(d.scale(to - from)))?])
}
