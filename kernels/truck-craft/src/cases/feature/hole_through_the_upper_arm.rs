//! A C-shaped bracket with a hole drilled through its upper arm only.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{Refusal, Solid, cut, extrude_polygon, rotated, translated, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let profile = extrude_polygon(
        &[
            [0.0, 0.0],
            [40.0, 0.0],
            [40.0, 6.0],
            [6.0, 6.0],
            [6.0, 24.0],
            [40.0, 24.0],
            [40.0, 30.0],
            [0.0, 30.0],
        ],
        20.0,
    )?;
    let turned = rotated(&profile, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], FRAC_PI_2)?;
    let bracket = translated(&turned, [0.0, 10.0, 0.0]);
    let drill = zcyl(28.0, 0.0, 10.0, 4.0, 21.0)?;
    cut(&bracket, &drill)
}
