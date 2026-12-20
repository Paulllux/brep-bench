//! A plate, the box from (0, −`width`/2, 0) to (`length`, `width`/2, `thickness`), less everything
//! a drum passes through as it slides without turning along d = (cos `lean`, sin `lean` · sin
//! `tilt`, sin `lean` · cos `tilt`): the drum of radius `radius` and length `span` with its axis
//! along x, the middle of its axis on the line through (`length`/2, 0, `thickness`/2) along d, from
//! where its axis is 2.5 · `radius` below the plate to where it is 3.5 · `radius` above it. Its
//! numbers from `BREP_BENCH_PARAMS`, the public instance's (`swept/drum-pushed-through-plate`)
//! where not given.
//!
//! Through the kernel's whole sweep of a solid (`sweep_solid`), as `swept/drum-plunged-aslant-into-
//! plate`: the drum, a solid of revolution about its axis whose meridian is the rectangle out to
//! `radius` along `span`, slid along d, and cut from the plate.
use crate::params::param;
use crate::solids::p;
use crate::solids::swept::{less_all, revolved_tool, slide_by, Piece};
use crate::Refusal;
use brep_kernel::{make_box_brep, sweep_solid, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let length = param("length", 20.0);
    let width = param("width", 10.0);
    let thickness = param("thickness", 4.0);
    let tilt = param("tilt", 0.0).to_radians();
    let radius = param("radius", 2.0);
    let lean = param("lean", 90.0).to_radians();
    let span = param("span", 8.0);
    let d = p(lean.cos(), lean.sin() * tilt.sin(), lean.sin() * tilt.cos());
    // the push's parameters at which the axis is 2.5 r below the underside and 3.5 r above the top
    let middle = p(length / 2.0, 0.0, thickness / 2.0);
    let from = (-2.5 * radius - thickness / 2.0) / d.z;
    let to = (thickness + 3.5 * radius - thickness / 2.0) / d.z;
    let start = middle.add(d.scale(from)).sub(p(span / 2.0, 0.0, 0.0));
    let plate = make_box_brep(p(0.0, -width / 2.0, 0.0), length, width, thickness)?;
    let drum = revolved_tool(start, p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0), &[
        Piece::Line { from: [0.0, 0.0], to: [radius, 0.0] },
        Piece::Line { from: [radius, 0.0], to: [radius, span] },
        Piece::Line { from: [radius, span], to: [0.0, span] },
        Piece::Line { from: [0.0, span], to: [0.0, 0.0] },
    ]);
    less_all(plate, vec![sweep_solid(&drum, &slide_by(d.scale(to - from)))?])
}
