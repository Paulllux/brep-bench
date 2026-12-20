//! The plate from (−20, −20, 0) to (20, 20, 10) with a hole on the z axis: a bore of diameter 8
//! from the bottom up to z = 6, then a 90° countersink widening to diameter 16 at the top; shrunk by 1.
use crate::solids::boolean::cut;
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_line, revolve_profile_brep, BrepSolid};
use std::f64::consts::TAU;

pub fn build() -> Result<BrepSolid, Refusal> {
    let at = |rho: f64, z: f64| p(rho, 0.0, z);
    // the hole's half section, run past the plate's faces, turned about z
    let section = [
        make_line(at(0.0, -1.0), at(4.0, -1.0))?,
        make_line(at(4.0, -1.0), at(4.0, 6.0))?,
        make_line(at(4.0, 6.0), at(9.0, 11.0))?,
        make_line(at(9.0, 11.0), at(0.0, 11.0))?,
        make_line(at(0.0, 11.0), at(0.0, -1.0))?,
    ];
    let hole = revolve_profile_brep(&section, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), TAU)?;
    let plate = cut(&make_box_brep(p(-20.0, -20.0, 0.0), 40.0, 40.0, 10.0)?, &hole)?;
    Ok(parallel(&plate, -1.0)?)
}
