//! Everything the box from (0, 0, 0) to (`length`, `width`, `height`) passes through as it slides
//! without turning by `distance` along the direction leaning `lean` degrees from +z toward the
//! direction in the xy plane turned `turn` degrees from +x toward +y. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's (`swept/box-slid-aslant`, the slide (8, 5, 3)) where
//! not given.
//!
//! Through the kernel's whole sweep of a solid (`sweep_solid`), as `swept/box-slid-aslant`: the box
//! as a convex polyhedron, its eight corners and six faces, slid by the vector.
use crate::params::param;
use crate::solids::p;
use crate::solids::swept::{box_tool, slide_by};
use crate::Refusal;
use brep_kernel::{sweep_solid, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let length = param("length", 10.0);
    let width = param("width", 6.0);
    let height = param("height", 4.0);
    let distance = param("distance", 98f64.sqrt());
    let lean = param("lean", (3.0 / 98f64.sqrt()).acos().to_degrees()).to_radians();
    let turn = param("turn", 5f64.atan2(8.0).to_degrees()).to_radians();
    let slide = p(lean.sin() * turn.cos(), lean.sin() * turn.sin(), lean.cos()).scale(distance);
    let tool = box_tool(p(0.0, 0.0, 0.0), p(length, 0.0, 0.0), p(0.0, width, 0.0),
        p(0.0, 0.0, height));
    Ok(sweep_solid(&tool, &slide_by(slide))?)
}
