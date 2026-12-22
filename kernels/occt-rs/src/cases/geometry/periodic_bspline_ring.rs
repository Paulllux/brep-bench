use crate::helpers::revolve;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const CORNERS: [(f64, f64); 4] = [(13.0, 3.0), (7.0, 3.0), (7.0, -3.0), (13.0, -3.0)];

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CORNERS.iter().map(|&(x, z)| Pnt::new(x, 0.0, z)).collect();
    let knots = vec![0.0, 1.0, 2.0, 3.0, 4.0];
    let mults = vec![1, 1, 1, 1, 1];
    let curve: HCurve = Arc::new(Curve::BSpline(BSplineCurve::new(
        poles, knots, mults, 2, true,
    )?));
    let edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(
        gp::ORIGIN,
        Dir::new(0.0, -1.0, 0.0)?,
    )));
    let disc = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    revolve(disc.as_shape(), gp::OZ, 2.0 * PI)
}
