//! Three balls united one after another.
use crate::shared::{Refusal, Solid, sphere, union};

pub fn build() -> Result<Solid, Refusal> {
    let a = sphere([0.0, 0.0, 0.0], 5.0)?;
    let b = sphere([7.0, 0.0, 0.0], 4.0)?;
    let c = sphere([10.0, 4.0, 0.0], 3.0)?;
    let ab = union(&a, &b)?;
    union(&ab, &c)
}
