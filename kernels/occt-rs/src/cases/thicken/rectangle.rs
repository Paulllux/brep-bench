use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const SIZE: (f64, f64) = (10.0, 8.0);
const THICKNESS: f64 = 2.0;

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

pub fn build() -> Result<Shape, Refusal> {
    let sheet = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(SIZE.0, 0.0, 0.0),
        Pnt::new(SIZE.0, SIZE.1, 0.0),
        Pnt::new(0.0, SIZE.1, 0.0),
    ])?;
    let solid = extrude(sheet.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;
    Ok(ensure_positive_volume(solid))
}
