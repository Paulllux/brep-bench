//! A bar plunged aslant into a plate, stopping inside.

use crate::helpers::{box_corners, extrude, polygon_face};
use crate::sweep::{cut_all, slid};
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const BAR_START: f64 = 6.0;
const BAR_LENGTH: f64 = 8.0;
const LEAN: f64 = 0.3;
const PUSH: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let corners = [
        Pnt::new(BAR_START, 0.0, -7.0),
        Pnt::new(BAR_START, 1.0, -6.0),
        Pnt::new(BAR_START, 0.0, -5.0),
        Pnt::new(BAR_START, -1.0, -6.0),
    ];
    let section = polygon_face(&corners)?;
    let bar = extrude(section.as_shape(), Vec3::new(BAR_LENGTH, 0.0, 0.0))?;
    let push = (PUSH * LEAN, 0.0, PUSH * (1.0 - LEAN * LEAN).sqrt());
    let swept = slid(&bar, push, &[])?;
    let plate = box_corners(Pnt::new(0.0, -5.0, 0.0), Pnt::new(20.0, 5.0, 4.0))?;
    cut_all(&plate, &swept)
}
