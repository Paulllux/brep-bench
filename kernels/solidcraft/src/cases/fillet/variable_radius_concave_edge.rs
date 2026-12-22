use crate::bench::polygon;
use crate::shared::fillet::rounded_square_to_edge;
use crate::Refusal;
use solidcore_ops::sweep::{extrude, DraftCorner};
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    let l = [(0.0, 0.0), (20.0, 0.0), (20.0, 4.0), (6.0, 4.0), (6.0, 12.0), (0.0, 12.0)].map(|(x, z)| [x, 0.0, z]);
    let block = extrude(&polygon(&l), [0.0, 1.0, 0.0], 10.0, 0.0, DraftCorner::Curvature, true)?;
    // the inside edge, radius 1 at its end on y = 0 growing linearly to 3 at y = 10
    rounded_square_to_edge(&block, [6.0, 5.0, 4.0], [6.0, 0.0, 4.0], 1.0, 3.0)
}
