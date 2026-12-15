//! A base from (-20, -12, 0) to (20, 12, 8) with two ears 6 thick standing on it, their tops half disks of radius
//! 12 about the line y = 0, z = 30, and a hole of radius 5 through both along that line.
use crate::solids::boolean::{cut, union};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut part = make_box_brep(p(-20.0, -12.0, 0.0), 40.0, 24.0, 8.0)?;
    let along = p(1.0, 0.0, 0.0);
    for x in [-12.0, 6.0] {
        let plate = make_box_brep(p(x, -12.0, 8.0), 6.0, 24.0, 22.0)?;
        let ear = union(&plate, &make_cylinder_brep(p(x, 0.0, 30.0), along, 12.0, 6.0)?)?;
        part = union(&part, &ear)?;
    }
    Ok(cut(&part, &make_cylinder_brep(p(-13.0, 0.0, 30.0), along, 5.0, 26.0)?)?)
}
