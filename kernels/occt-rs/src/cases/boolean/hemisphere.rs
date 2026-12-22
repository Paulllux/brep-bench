use crate::helpers::{box_corners, cut, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    // Cut away everything below the xy plane using a box enclosing the entire z < 0 half.
    let extent = RADIUS + 5.0;
    let below = box_corners(
        Pnt::new(-extent, -extent, -extent),
        Pnt::new(extent, extent, 0.0),
    )?;
    cut(&ball, &below)
}
