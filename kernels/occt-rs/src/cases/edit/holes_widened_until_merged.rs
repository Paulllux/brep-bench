//! A plate's two holes widened from radius 3 to 6, until they merge.
//!
//! The kernel offsets no single face of a solid, so each hole is drilled again, wider, on its axis;
//! the Booleans trim the walls where they meet.
use crate::helpers::{box_corners, drilled};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let mut plate = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 8.0))?;
    for radius in [3.0, 3.0 + 3.0] {
        for x in [15.0, 25.0] {
            plate = drilled(&plate, x, 15.0, radius, -1.0, 9.0)?;
        }
    }
    Ok(plate)
}
