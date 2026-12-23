//! An L-shaped outline in the xy plane extruded 8 along +z.
use crate::shared::{Refusal, Solid, extrude_polygon};

pub fn build() -> Result<Solid, Refusal> {
    extrude_polygon(
        &[
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 5.0],
            [5.0, 5.0],
            [5.0, 15.0],
            [0.0, 15.0],
        ],
        8.0,
    )
}
