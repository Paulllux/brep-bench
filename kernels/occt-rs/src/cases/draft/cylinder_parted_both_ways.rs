use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::PI;

const RADIUS: f64 = 10.0;
const HEIGHT: f64 = 20.0;
const PARTING: f64 = 10.0;
const DRAFT_DEG: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let t = DRAFT_DEG.to_radians().tan();
    let r_bot = RADIUS - PARTING * t;
    let r_top = RADIUS - (HEIGHT - PARTING) * t;

    let section = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(r_bot, 0.0, 0.0),
        Pnt::new(RADIUS, 0.0, PARTING),
        Pnt::new(r_top, 0.0, HEIGHT),
        Pnt::new(0.0, 0.0, HEIGHT),
    ])?;
    let mut solid = revolve(
        section.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::from_d(D::Z)),
        2.0 * PI,
    )?;
    if occt_gprop::volume_properties(&solid, false, false)?.mass() < 0.0 {
        solid = solid.reversed();
    }
    Ok(solid)
}
