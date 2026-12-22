use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    // Sphere poles lie on the z axis at (0, 0, ±5), both in the cutting yz plane x = 0.
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let behind = box_corners(
        Pnt::new(-2.0 * RADIUS, -2.0 * RADIUS, -2.0 * RADIUS),
        Pnt::new(0.0, 2.0 * RADIUS, 2.0 * RADIUS),
    )?;
    cut(&ball, &behind)
}
