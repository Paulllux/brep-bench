use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, Ellipse, Plane, Surface};
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const ACROSS: f64 = 1.0;
const DOWN: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let centre = Pnt::new(RADIUS - ACROSS, 0.0, HEIGHT - DOWN);
    let frame = Ax2::new(centre, Dir::new(0.0, -1.0, 0.0)?, gp::DZ)?;
    let el = Arc::new(Curve::Ellipse(Ellipse::new(frame, DOWN, ACROSS)?));
    let quarter = MakeEdge::curve_params(&el, -0.5 * PI, 0.0)?.edge()?.clone();
    let seg = |a: (f64, f64), b: (f64, f64)| {
        Ok::<_, Refusal>(MakeEdge::from_points(&Pnt::new(a.0, 0.0, a.1), &Pnt::new(b.0, 0.0, b.1))?.edge()?.clone())
    };
    let edges = [
        quarter,
        seg((RADIUS - ACROSS, HEIGHT), (0.0, HEIGHT))?,
        seg((0.0, HEIGHT), (0.0, 0.0))?,
        seg((0.0, 0.0), (RADIUS, 0.0))?,
        seg((RADIUS, 0.0), (RADIUS, HEIGHT - DOWN))?,
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DY)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    revolve(face.as_shape(), gp::OZ, 2.0 * PI)
}
