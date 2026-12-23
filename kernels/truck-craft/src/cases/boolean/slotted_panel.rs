//! A panel pierced by 108 stadium slots cut one after another.
use crate::shared::{Refusal, Solid, block, cut, union, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let mut panel = block([0.0, 0.0, 0.0], [200.0, 120.0, 3.0])?;
    for i in 0..12 {
        for j in 0..9 {
            let cx = 12.0 + 16.0 * i as f64;
            let cy = 12.0 + 12.0 * j as f64;
            let left = zcyl(cx - 4.0, cy, -1.0, 2.0, 5.0)?;
            let right = zcyl(cx + 4.0, cy, -1.0, 2.0, 5.0)?;
            let middle = block([cx - 4.0, cy - 2.0, -1.0], [cx + 4.0, cy + 2.0, 4.0])?;
            let ends = union(&left, &right)?;
            let slot = union(&ends, &middle)?;
            panel = cut(&panel, &slot)?;
        }
    }
    Ok(panel)
}
