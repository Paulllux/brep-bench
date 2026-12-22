use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let origin = Pnt::new(0.0, 0.0, 0.0);
    let poles = vec![
        Pnt::new(9.0, 0.0, 0.0),
        Pnt::new(12.0, 0.0, 4.0),
        Pnt::new(9.0, 0.0, 10.0),
        Pnt::new(0.0, 0.0, 10.0),
    ];
    let rim = poles[0];
    let top = poles[poles.len() - 1];

    let bezier: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    let e_base = MakeEdge::from_points(&origin, &rim)?.edge()?.clone();
    let e_dome = MakeEdge::curve(&bezier)?.edge()?.clone();
    let e_axis = MakeEdge::from_points(&top, &origin)?.edge()?.clone();

    let wire_maker = MakeWire::from_edges(&[e_base, e_dome, e_axis])?;
    if !wire_maker.is_done() {
        return Err("the profile's three edges did not join into a wire".into());
    }
    let xz_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        origin,
        D::NY,
        D::X,
    ))));
    let region = MakeFace::surface_wire(&xz_plane, wire_maker.wire()?, true)?
        .face_result()?
        .clone();
    revolve(region.as_shape(), gp::OZ, TAU)
}
