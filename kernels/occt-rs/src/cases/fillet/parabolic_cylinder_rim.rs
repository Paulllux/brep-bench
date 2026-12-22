use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, Plane, Surface};
use occt_gp::{gp, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const SETBACK: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles = vec![
        Pnt::new(RADIUS - SETBACK, 0.0, HEIGHT),
        Pnt::new(RADIUS, 0.0, HEIGHT),
        Pnt::new(RADIUS, 0.0, HEIGHT - SETBACK),
    ];
    let parabola = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    let seg = |a: (f64, f64), b: (f64, f64)| {
        Ok::<_, Refusal>(MakeEdge::from_points(&Pnt::new(a.0, 0.0, a.1), &Pnt::new(b.0, 0.0, b.1))?.edge()?.clone())
    };
    let edges = [
        MakeEdge::curve(&parabola)?.edge()?.clone(),
        seg((RADIUS, HEIGHT - SETBACK), (RADIUS, 0.0))?,
        seg((RADIUS, 0.0), (0.0, 0.0))?,
        seg((0.0, 0.0), (0.0, HEIGHT))?,
        seg((0.0, HEIGHT), (RADIUS - SETBACK, HEIGHT))?,
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DY)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    revolve(face.as_shape(), gp::OZ, 2.0 * PI)
}
