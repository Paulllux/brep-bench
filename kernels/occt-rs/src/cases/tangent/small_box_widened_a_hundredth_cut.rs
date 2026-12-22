use crate::helpers::{box_corners, cut};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const SIDE: f64 = 0.0015;
const WIDER: f64 = 0.001515;
const HEIGHT: f64 = 0.0015;

pub fn build() -> Result<Shape, Refusal> {
    let wider = box_corners(
        Pnt::new(-WIDER / 2.0, -WIDER / 2.0, 0.0),
        Pnt::new(WIDER / 2.0, WIDER / 2.0, HEIGHT),
    )?;
    let prism = box_corners(
        Pnt::new(-SIDE / 2.0, -SIDE / 2.0, 0.0),
        Pnt::new(SIDE / 2.0, SIDE / 2.0, HEIGHT),
    )?;
    cut(&wider, &prism)
}
