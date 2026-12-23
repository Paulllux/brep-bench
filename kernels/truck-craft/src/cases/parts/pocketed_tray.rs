//! An open tray with four blind-bored standoffs inside its pocket.
use crate::shared::{Refusal, Solid, block, cut, cylinder, union};

pub fn build() -> Result<Solid, Refusal> {
    let blank = block([-36.0, 0.0, -24.0], [36.0, 16.0, 24.0])?;
    let pocket = block([-33.0, 0.0, -21.0], [33.0, 13.0, 21.0])?;
    let mut tray = cut(&blank, &pocket)?;
    let centers = [(26.0, 14.0), (-26.0, 14.0), (-26.0, -14.0), (26.0, -14.0)];
    for (cx, cz) in centers {
        let post = cylinder([cx, 5.0, cz], [0.0, 1.0, 0.0], 5.0, 9.0)?;
        tray = union(&tray, &post)?;
    }
    for (cx, cz) in centers {
        let bore = cylinder([cx, 5.0, cz], [0.0, 1.0, 0.0], 2.0, 8.0)?;
        tray = cut(&tray, &bore)?;
    }
    Ok(tray)
}
