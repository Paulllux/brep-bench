use crate::shared::fillet::rounded_square_to_edge;
use crate::Refusal;
use solidcore_ops::{make_box, Body};

pub fn build() -> Result<Body, Refusal> {
    let cube = make_box([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    // radius 2 at the end on the bottom, shrinking linearly to nought at the corner (10, 10, 10)
    rounded_square_to_edge(&cube, [10.0, 10.0, 5.0], [10.0, 10.0, 0.0], 2.0, 0.0)
}
