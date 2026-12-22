use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_topo::Shape;

const BOTTOM_RADIUS: f64 = 6.0;
const TOP_RADIUS: f64 = 3.0;
const HEIGHT: f64 = 4.0;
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
    let slant = ((BOTTOM_RADIUS - TOP_RADIUS).powi(2) + HEIGHT.powi(2)).sqrt();
    let nr = HEIGHT / slant;
    let nz = (BOTTOM_RADIUS - TOP_RADIUS) / slant;
    let pts = [
        Pnt::new(BOTTOM_RADIUS, 0.0, 0.0),
        Pnt::new(BOTTOM_RADIUS + THICKNESS * nr, 0.0, THICKNESS * nz),
        Pnt::new(TOP_RADIUS + THICKNESS * nr, 0.0, HEIGHT + THICKNESS * nz),
        Pnt::new(TOP_RADIUS, 0.0, HEIGHT),
    ];
    let section = polygon_face(&pts)?;
    let oz = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);
    let solid = MakeRevol::full(section.as_shape(), &oz, true)?
        .shape()
        .clone();
    Ok(ensure_positive_volume(solid))
}
