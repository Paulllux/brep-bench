//! Four radius-10 balls in common at the vertices of a regular tetrahedron of side 10.
use crate::shared::{Refusal, Solid, common, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let s3 = 3.0_f64.sqrt();
    let a = sphere([0.0, 0.0, 0.0], 10.0)?;
    let b = sphere([10.0, 0.0, 0.0], 10.0)?;
    let c = sphere([5.0, 5.0 * s3, 0.0], 10.0)?;
    let d = sphere([5.0, 5.0 * s3 / 3.0, 10.0 * (2.0 / 3.0_f64).sqrt()], 10.0)?;
    let ab = common(&a, &b)?;
    let cd = common(&c, &d)?;
    common(&ab, &cd)
}
