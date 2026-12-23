//! A square-bored stock united with a diamond prismatic plug.
use crate::shared::{Refusal, Solid, block, cut, extrude_polygon, union};

pub fn build() -> Result<Solid, Refusal> {
    let stock = block([-2.0, -2.0, 0.0], [2.0, 2.0, 1.0])?;
    let bore = block([-1.0, -1.0, -1.0], [1.0, 1.0, 2.0])?;
    let bored = cut(&stock, &bore)?;
    let plug = extrude_polygon(&[[1.5, 0.0], [0.0, 1.5], [-1.5, 0.0], [0.0, -1.5]], 1.0)?;
    union(&bored, &plug)
}
