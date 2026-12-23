//! The chain of three balls cut by the plane z = 0, keeping z >= 0.
use crate::shared::{Refusal, Solid, block, cut, sphere, union};

pub fn build() -> Result<Solid, Refusal> {
    let a = sphere([0.0, 0.0, 0.0], 5.0)?;
    let b = sphere([7.0, 0.0, 0.0], 4.0)?;
    let c = sphere([10.0, 4.0, 0.0], 3.0)?;
    let ab = union(&a, &b)?;
    let chain = union(&ab, &c)?;
    let below = block([-20.0, -20.0, -20.0], [30.0, 30.0, 0.0])?;
    cut(&chain, &below)
}
