//! Extrude the grooved section from y = 10 to y = 0. The lower semicircle of radius 5
//! spans the full width of the block and meets both walls tangentially at z = 30.
//! The two-distance chamfer measures each setback as a chord, including on the groove.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{chamfer_edges_asymmetric, extrude_profile_brep, make_arc, make_line, BrepSolid};
use std::f64::consts::PI;

pub fn build() -> Result<BrepSolid, Refusal> {
    let at = |x, z| p(x, 10.0, z);
    let section = [
        make_line(at(0.0, 0.0), at(10.0, 0.0))?,
        make_line(at(10.0, 0.0), at(10.0, 30.0))?,
        make_arc(at(5.0, 30.0), p(1.0, 0.0, 0.0), p(0.0, 0.0, -1.0), 5.0, 0.0, PI)?,
        make_line(at(0.0, 30.0), at(0.0, 0.0))?,
    ];
    let mut block = extrude_profile_brep(&section, p(0.0, -1.0, 0.0), 10.0)?;
    for x in [0.0, 10.0] {
        block = chamfer_edges_asymmetric(&block, &[p(x, 5.0, 30.0)], None, 3.0, 3.0, None)?;
    }
    Ok(block)
}
