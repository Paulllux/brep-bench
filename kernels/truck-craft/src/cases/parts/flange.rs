//! A bored mounting flange with six bolt holes around a raised hub.
use std::f64::consts::TAU;

use crate::shared::{Refusal, Solid, cut, union, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let plate = zcyl(0.0, 0.0, 0.0, 32.0, 6.0)?;
    let hub = zcyl(0.0, 0.0, 6.0, 15.0, 10.0)?;
    let mut flange = union(&plate, &hub)?;
    let bore = zcyl(0.0, 0.0, -1.0, 8.0, 18.0)?;
    flange = cut(&flange, &bore)?;
    for k in 0..6 {
        let angle = TAU * k as f64 / 6.0;
        let cx = 24.0 * angle.cos();
        let cy = 24.0 * angle.sin();
        let drill = zcyl(cx, cy, -1.0, 3.0, 8.0)?;
        flange = cut(&flange, &drill)?;
    }
    Ok(flange)
}
