//! An L-shaped block whose inside corner is rounded away by radius 7.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{Refusal, Solid, extrude_polygon, fillet_selected, rotated, translated};

pub fn build() -> Result<Solid, Refusal> {
    let along_z = extrude_polygon(
        &[
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 3.0],
            [3.0, 3.0],
            [3.0, 10.0],
            [0.0, 10.0],
        ],
        10.0,
    )?;
    let turned = rotated(&along_z, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], FRAC_PI_2)?;
    let block = translated(&turned, [0.0, 10.0, 0.0]);
    fillet_selected(&block, 7.0, |a, b| {
        (a.x - 3.0).abs() < 1.0e-6
            && (b.x - 3.0).abs() < 1.0e-6
            && (a.z - 3.0).abs() < 1.0e-6
            && (b.z - 3.0).abs() < 1.0e-6
    })
}
