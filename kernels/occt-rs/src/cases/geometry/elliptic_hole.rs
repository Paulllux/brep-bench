use crate::helpers::{box_corners, cut, extrude};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, Ellipse, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const A: f64 = 6.0;
const B: f64 = 3.0;
const DEPTH: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-12.0, -8.0, 0.0), Pnt::new(12.0, 8.0, DEPTH))?;
    let frame = Ax2::new(Pnt::new(0.0, 0.0, -1.0), gp::DZ, gp::DX)?;
    let rim: HCurve = Arc::new(Curve::Ellipse(Ellipse::new(frame, A, B)?));
    let edge = MakeEdge::curve(&rim)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&frame))));
    let disc = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    let drill = extrude(disc.as_shape(), Vec3::new(0.0, 0.0, DEPTH + 2.0))?;
    cut(&block, &drill)
}
