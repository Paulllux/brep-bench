use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const LENGTH: f64 = 20.0;
const WIDTH: f64 = 12.0;
const HEIGHT: f64 = 10.0;
const DRAFT_DEG: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let inset = HEIGHT * DRAFT_DEG.to_radians().tan();
    let profile = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(LENGTH, 0.0, 0.0),
        Pnt::new(LENGTH - inset, 0.0, HEIGHT),
        Pnt::new(0.0, 0.0, HEIGHT),
    ])?;
    extrude(profile.as_shape(), Vec3::new(0.0, WIDTH, 0.0))
}
