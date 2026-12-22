use crate::shared::fillet::rounded_square_to_edge;
use crate::Refusal;
use solidcore_ops::{make_box, Body};

pub fn build() -> Result<Body, Refusal> {
    let cube = make_box([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    // radius 1 at the end at (10, 10, 0), growing linearly to 2 at the other
    rounded_square_to_edge(&cube, [10.0, 10.0, 5.0], [10.0, 10.0, 0.0], 1.0, 2.0)
}
