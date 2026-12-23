//! A square bar mitered around a 120-degree corner in the xy plane.
use crate::shared::{Refusal, Solid, extrude_polygon, translated};

pub fn build() -> Result<Solid, Refusal> {
    let s = 3.0_f64.sqrt();
    let bar = extrude_polygon(
        &[
            [0.0, -5.0],
            [40.0 + 5.0 * s, -5.0],
            [20.0 + 2.5 * s, 20.0 * s + 2.5],
            [20.0 - 2.5 * s, 20.0 * s - 2.5],
            [40.0 - 5.0 * s, 5.0],
            [0.0, 5.0],
        ],
        10.0,
    )?;
    Ok(translated(&bar, [0.0, 0.0, -5.0]))
}
