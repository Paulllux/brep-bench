//! A 400 × 400 × 2 plate drilled on a 4 mm square pitch. All 10,000 cylinders
//! run from z = −1 to z = 3, a millimetre past each face of the plate.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{boolean_operation_nary, make_box_brep, make_cylinder_brep, BooleanOperation, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut operands = Vec::with_capacity(1 + 100 * 100);
    operands.push(make_box_brep(p(0.0, 0.0, 0.0), 400.0, 400.0, 2.0)?);
    for j in 0..100 {
        for i in 0..100 {
            let base = p(2.0 + 4.0 * i as f64, 2.0 + 4.0 * j as f64, -1.0);
            operands.push(make_cylinder_brep(base, p(0.0, 0.0, 1.0), 1.5, 4.0)?);
        }
    }
    Ok(boolean_operation_nary(&operands, BooleanOperation::Subtract)?)
}
