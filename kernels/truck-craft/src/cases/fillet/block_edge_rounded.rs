//! A parameterized rectangular block with the x = length, y = width edge rounded.
use crate::params::param;
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let length = param("length", 10.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let round = param("round", 2.0);
    let block = block_size([0.0, 0.0, 0.0], [length, width, height])?;
    fillet_selected(&block, round, |a, b| {
        (a.x - length).abs() < 1.0e-6
            && (b.x - length).abs() < 1.0e-6
            && (a.y - width).abs() < 1.0e-6
            && (b.y - width).abs() < 1.0e-6
    })
}
