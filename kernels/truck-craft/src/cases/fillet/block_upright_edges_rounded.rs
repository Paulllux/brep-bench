//! A parameterized block with the first `count` upright edges rounded.
use crate::params::param;
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let length = param("length", 10.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let round = param("round", 2.0);
    let count = param("count", 1.0).round().clamp(1.0, 4.0) as usize;
    let block = block_size([0.0, 0.0, 0.0], [length, width, height])?;
    let corners = [
        (length, width),
        (0.0, width),
        (0.0, 0.0),
        (length, 0.0),
    ];
    let chosen = &corners[..count];
    fillet_selected(&block, round, |a, b| {
        (a.x - b.x).abs() < 1.0e-6
            && (a.y - b.y).abs() < 1.0e-6
            && chosen.iter().any(|&(x, y)| {
                (a.x - x).abs() < 1.0e-6 && (a.y - y).abs() < 1.0e-6
            })
    })
}
