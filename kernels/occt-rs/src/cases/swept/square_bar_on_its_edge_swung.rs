//! A square bar standing on its edge, swung a quarter turn.

use crate::helpers::{extrude, polygon_face};
use crate::sweep::{flat_contacts_turned, turned, united, SPAN};
use crate::Refusal;
use occt_gp::{gp, Pnt, Vec3};
use occt_topo::Shape;

const HEIGHT: f64 = 3.0;
const TURN: f64 = 90.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts = [
        Pnt::new(4.0, 0.0, 0.0),
        Pnt::new(6.0, 2.0, 0.0),
        Pnt::new(8.0, 0.0, 0.0),
        Pnt::new(6.0, -2.0, 0.0),
    ];
    let square = polygon_face(&pts)?;
    let bar = extrude(square.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let cuts = flat_contacts_turned(&bar, gp::OZ)?;
    united(&turned(&bar, gp::OZ, TURN, &cuts, SPAN)?)
}
