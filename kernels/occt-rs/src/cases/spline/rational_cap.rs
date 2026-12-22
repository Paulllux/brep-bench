use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let s3 = 3.0_f64.sqrt();
    let foot = Pnt::new(0.0, 0.0, -5.0);
    let rim = Pnt::new(5.0 * s3, 0.0, -5.0);
    let mid = Pnt::new(10.0 * s3, 0.0, 10.0);
    let top = Pnt::new(0.0, 0.0, 10.0);

    let bezier: HCurve = Arc::new(Curve::Bezier(BezierCurve::new_rational(
        vec![rim, mid, top],
        vec![1.0, 0.5, 1.0],
    )?));

    let e_base = MakeEdge::from_points(&foot, &rim)?.edge()?.clone();
    let e_arc = MakeEdge::curve(&bezier)?.edge()?.clone();
    let e_axis = MakeEdge::from_points(&top, &foot)?.edge()?.clone();

    let wire_maker = MakeWire::from_edges(&[e_base, e_arc, e_axis])?;
    if !wire_maker.is_done() {
        return Err("the profile's three edges did not join into a wire".into());
    }
    let xz_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let region = MakeFace::surface_wire(&xz_plane, wire_maker.wire()?, true)?
        .face_result()?
        .clone();
    revolve(region.as_shape(), gp::OZ, TAU)
}
