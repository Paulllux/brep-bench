use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax3, Pnt, Vec3, D};
use occt_topo::Shape;
use std::sync::Arc;

const CONTROL: [(f64, f64); 12] = [
    (14.0, 0.0),
    (12.0, 8.0),
    (4.0, 6.0),
    (0.0, -21.0 / 8.0),
    (-4.0, 6.0),
    (-12.0, 8.0),
    (-14.0, 0.0),
    (-12.0, -8.0),
    (-4.0, -6.0),
    (0.0, 21.0 / 8.0),
    (4.0, -6.0),
    (12.0, -8.0),
];
const DEGREE: i32 = 3;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let n = CONTROL.len();
    let poles: Vec<Pnt> = CONTROL.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let knots: Vec<f64> = (0..=n).map(|i| i as f64).collect();
    let mults = vec![1; n + 1];
    let curve: HCurve = Arc::new(Curve::BSpline(BSplineCurve::new(
        poles, knots, mults, DEGREE, true,
    )?));
    let edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let wire_maker = MakeWire::from_edges(&[edge])?;
    if !wire_maker.is_done() {
        return Err("the closed spline did not make a wire".into());
    }
    let xy_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_d(D::Z))));
    let section = MakeFace::surface_wire(&xy_plane, wire_maker.wire()?, true)?;
    if !section.is_done() {
        return Err("MakeFace could not fill the peanut".into());
    }
    extrude(section.face_result()?.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))
}
