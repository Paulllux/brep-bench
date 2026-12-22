use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const LEG: f64 = 10.0;
const WIDTH: f64 = 8.0;
const THICKNESS: f64 = 1.0;

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

pub fn build() -> Result<Shape, Refusal> {
    let pts = [
        Pnt::new(-THICKNESS, 0.0, -THICKNESS),
        Pnt::new(LEG, 0.0, -THICKNESS),
        Pnt::new(LEG, 0.0, 0.0),
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(0.0, 0.0, LEG),
        Pnt::new(-THICKNESS, 0.0, LEG),
    ];
    let section = polygon_face(&pts)?;
    let solid = extrude(section.as_shape(), Vec3::new(0.0, WIDTH, 0.0))?;
    Ok(ensure_positive_volume(solid))
}
