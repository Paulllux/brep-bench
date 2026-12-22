use crate::helpers::extrude;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, Ellipse, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const A: f64 = 5.0;
const B: f64 = 3.0;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let rim: HCurve = Arc::new(Curve::Ellipse(Ellipse::new(gp::XOY, A, B)?));
    let edge = MakeEdge::curve(&rim)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&gp::XOY))));
    let end = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    extrude(end.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))
}
