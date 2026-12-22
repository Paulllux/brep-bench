use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_topo::Shape;
use std::f64::consts::PI;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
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
    let r_out = RADIUS + THICKNESS;
    let pts = [
        Pnt::new(RADIUS, 0.0, 0.0),
        Pnt::new(r_out, 0.0, 0.0),
        Pnt::new(r_out, 0.0, HEIGHT),
        Pnt::new(RADIUS, 0.0, HEIGHT),
    ];
    let section = polygon_face(&pts)?;
    let oz = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);
    let solid = MakeRevol::new(section.as_shape(), &oz, PI, true)?
        .shape()
        .clone();
    Ok(ensure_positive_volume(solid))
}
