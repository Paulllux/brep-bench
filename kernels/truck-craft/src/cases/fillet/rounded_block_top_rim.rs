//! A 20 x 12 x 5 block with upright edges rounded to 3, then top rim rounded to 1.
use crate::shared::{Refusal, Solid, block, fillet_endpoints, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let block = block([-10.0, -6.0, 0.0], [10.0, 6.0, 5.0])?;
    let uprights = fillet_selected(&block, 3.0, |a, b| {
        (a.x - b.x).abs() < 1.0e-6
            && (a.y - b.y).abs() < 1.0e-6
            && (a.z - b.z).abs() > 1.0e-6
    })?;
    fillet_endpoints(&uprights, 1.0, |p| (p.z - 5.0).abs() < 1.0e-6)
}
