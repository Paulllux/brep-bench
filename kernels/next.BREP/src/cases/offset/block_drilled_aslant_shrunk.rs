//! The box from the origin to (40, 30, 20), drilled through from top to bottom by a hole of
//! diameter 8 whose axis passes through (20, 15, 10) leaning 30° from z toward +x, shrunk by 3/2.
use crate::solids::boolean::{drilled_aslant, leaning};
use crate::solids::offset::parallel;
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    let drilled = drilled_aslant((40.0, 30.0, 20.0), (20.0, 15.0), leaning(30.0, 0.0), 4.0)?;
    Ok(parallel(&drilled, -1.5)?)
}
