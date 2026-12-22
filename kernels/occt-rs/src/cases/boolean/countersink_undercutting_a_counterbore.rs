use crate::helpers::{cone, cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const AXIS_X: f64 = 59.9;
const AXIS_Y: f64 = 0.0;
const HOLE_RADIUS: f64 = 3.5;
const HOLE_DEPTH: f64 = 15.0;
const SINK_RADIUS: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    let disc = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -20.0), gp::DZ),
        100.0,
        40.0,
    )?;
    let counterbore = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ),
        60.0,
        21.0,
    )?;
    let body = cut(&disc, &counterbore)?;
    let hole = cylinder(
        Ax2::from_pnt_dir(Pnt::new(AXIS_X, AXIS_Y, -HOLE_DEPTH), gp::DZ),
        HOLE_RADIUS,
        HOLE_DEPTH,
    )?;
    let body = cut(&body, &hole)?;
    let sink = cone(
        Ax2::from_pnt_dir(Pnt::new(AXIS_X, AXIS_Y, -SINK_RADIUS), gp::DZ),
        0.0,
        SINK_RADIUS,
        SINK_RADIUS,
    )?;
    cut(&body, &sink)
}
