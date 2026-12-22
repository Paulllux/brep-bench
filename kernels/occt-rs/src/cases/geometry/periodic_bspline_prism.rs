use crate::helpers::extrude;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const CORNERS: [(f64, f64); 4] = [(10.0, 10.0), (-10.0, 10.0), (-10.0, -10.0), (10.0, -10.0)];
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CORNERS.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let knots = vec![0.0, 1.0, 2.0, 3.0, 4.0];
    let mults = vec![1, 1, 1, 1, 1];
    let curve: HCurve = Arc::new(Curve::BSpline(BSplineCurve::new(
        poles, knots, mults, 2, true,
    )?));
    let edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&gp::XOY))));
    let end = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    extrude(end.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))
}
