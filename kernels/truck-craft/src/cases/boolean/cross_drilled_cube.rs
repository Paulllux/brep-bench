//! A 30-cube drilled by fifteen radius-2.5 holes along x, y and z.
use crate::shared::{Refusal, Solid, block_size, cut, cylinder, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let mut solid = block_size([0.0, 0.0, 0.0], [30.0, 30.0, 30.0])?;
    let offsets = [7.5, 15.0, 22.5];
    for offset in offsets {
        let along_x = cylinder([-1.0, offset, 15.0], [1.0, 0.0, 0.0], 2.5, 32.0)?;
        solid = cut(&solid, &along_x)?;
    }
    for offset in offsets {
        let along_y = cylinder([offset, -1.0, 15.0], [0.0, 1.0, 0.0], 2.5, 32.0)?;
        solid = cut(&solid, &along_y)?;
    }
    for x in offsets {
        for y in offsets {
            let along_z = zcyl(x, y, -1.0, 2.5, 32.0)?;
            solid = cut(&solid, &along_z)?;
        }
    }
    Ok(solid)
}
