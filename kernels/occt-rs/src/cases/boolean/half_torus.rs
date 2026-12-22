use crate::helpers::{box_corners, cut, torus};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;

const MAJOR_RADIUS: f64 = 10.0;
const MINOR_RADIUS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let t = torus(gp::XOY, MAJOR_RADIUS, MINOR_RADIUS)?;
    // Cut away everything where x < 0 using a box enclosing the entire x < 0 half of the torus.
    let extent = MAJOR_RADIUS + MINOR_RADIUS + 4.0;
    let negative_x = box_corners(
        Pnt::new(-extent, -extent, -extent),
        Pnt::new(0.0, extent, extent),
    )?;
    cut(&t, &negative_x)
}
