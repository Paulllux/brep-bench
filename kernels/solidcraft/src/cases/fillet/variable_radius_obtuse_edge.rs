use crate::bench::polygon;
use crate::shared::fillet::rounded_square_to_edge;
use crate::Refusal;
use solidcore_ops::sweep::{extrude, DraftCorner};
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    let corners: Vec<[f64; 3]> =
        (0..6).map(|k| (60.0 * k as f64).to_radians()).map(|a| [6.0 * a.cos(), 6.0 * a.sin(), 0.0]).collect();
    let prism = extrude(&polygon(&corners), [0.0, 0.0, 1.0], 10.0, 0.0, DraftCorner::Curvature, true)?;
    // the edge through (6, 0), radius 1 at the bottom growing linearly to 4 at the top
    rounded_square_to_edge(&prism, [6.0, 0.0, 5.0], [6.0, 0.0, 0.0], 1.0, 4.0)
}
