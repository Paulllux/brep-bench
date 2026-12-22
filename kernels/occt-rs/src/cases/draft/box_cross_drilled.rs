use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_topo::Shape;

const LENGTH: f64 = 30.0;
const WIDTH: f64 = 20.0;
const HEIGHT: f64 = 20.0;
const RADIUS: f64 = 4.0;
const AXIS_Y: f64 = 10.0;
const AXIS_Z: f64 = 10.0;
const DRAFT_DEG: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let inset = HEIGHT * DRAFT_DEG.to_radians().tan();
    let profile = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(LENGTH, 0.0, 0.0),
        Pnt::new(LENGTH - inset, 0.0, HEIGHT),
        Pnt::new(inset, 0.0, HEIGHT),
    ])?;
    let body = extrude(profile.as_shape(), Vec3::new(0.0, WIDTH, 0.0))?;
    let drill = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(-1.0, AXIS_Y, AXIS_Z), D::X, D::Z),
        RADIUS,
        LENGTH + 2.0,
    )?;
    cut(&body, &drill)
}
