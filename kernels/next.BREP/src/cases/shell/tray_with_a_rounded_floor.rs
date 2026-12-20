//! A block `length` × `width` × `height` at the origin, its four upright edges and the four edges
//! of its floor rounded to `round`, shelled inward to a wall `thickness` thick, open at its top.
//! Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given.
use crate::params::param;
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 14.0), param("height", 10.0));
    let (round, thickness) = (param("round", 2.0), param("thickness", 1.0));
    let block = make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    let (x, y, z) = (length / 2.0, width / 2.0, height / 2.0);
    let middles = [
        p(0.0, 0.0, z), p(length, 0.0, z), p(0.0, width, z), p(length, width, z),
        p(x, 0.0, 0.0), p(x, width, 0.0), p(0.0, y, 0.0), p(length, y, 0.0),
    ];
    let tray = fillet_edges(&block, &middles, None, round, false, None)?;
    shell(&tray, &[p(x, y, height)], thickness)
}
