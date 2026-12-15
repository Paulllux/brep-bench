//! A tube about the z axis, 20 high, of outside radius 12 and bore 8, united with an arm, the box from
//! (0, -5, 5) to (40, 5, 15), that reaches into the bore; then bored again by the same radius 8.
use crate::solids::boolean::{cut, union};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let up = p(0.0, 0.0, 1.0);
    let bore = make_cylinder_brep(p(0.0, 0.0, -1.0), up, 8.0, 22.0)?;
    let tube = cut(&make_cylinder_brep(p(0.0, 0.0, 0.0), up, 12.0, 20.0)?, &bore)?;
    let lever = union(&tube, &make_box_brep(p(0.0, -5.0, 5.0), 40.0, 10.0, 10.0)?)?;
    Ok(cut(&lever, &bore)?)
}
