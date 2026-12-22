use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakePolygon, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_geom::{Circle, Curve, HCurve};
use occt_geomfill::law::{LawFunc, LawLinear};
use occt_gp::{gp, Pnt};
use occt_topo::{Shape, Wire};
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const BEND_RADIUS: f64 = 30.0;
const TURN: f64 = FRAC_PI_2;
const HALF_START: f64 = 9.0;
const HALF_END: f64 = 6.0;
const WALL: f64 = 2.0;

fn square(half: f64) -> Result<Wire, Refusal> {
    let pts = [
        Pnt::new(BEND_RADIUS - half, 0.0, -half),
        Pnt::new(BEND_RADIUS + half, 0.0, -half),
        Pnt::new(BEND_RADIUS + half, 0.0, half),
        Pnt::new(BEND_RADIUS - half, 0.0, half),
    ];
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

fn tapered(start: f64, end: f64, arc: &Wire) -> Result<Shape, Refusal> {
    let law = LawLinear::with_values(0.0, 1.0, TURN, end / start);
    let mut pipe = MakePipeShell::new(arc);
    pipe.set_mode_frenet(true)?;
    pipe.set_law(square(start)?.as_shape(), LawFunc::Linear(law), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the scaled square".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept square did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let arc_curve: HCurve = Arc::new(Curve::Circle(Circle::new(gp::XOY, BEND_RADIUS)?));
    let arc_edge = MakeEdge::curve_params(&arc_curve, 0.0, TURN)?.edge()?.clone();
    let arc = MakeWire::from_edges(&[arc_edge])?.wire()?.clone();

    let outside = tapered(HALF_START, HALF_END, &arc)?;
    let hole = tapered(HALF_START - WALL, HALF_END - WALL, &arc)?;
    cut(&outside, &hole)
}
