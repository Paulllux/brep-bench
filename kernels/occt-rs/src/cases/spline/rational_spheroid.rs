use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let poles = vec![
        Pnt::new(0.0, 0.0, -10.0),
        Pnt::new(6.0, 0.0, -10.0),
        Pnt::new(6.0, 0.0, 0.0),
        Pnt::new(6.0, 0.0, 10.0),
        Pnt::new(0.0, 0.0, 10.0),
    ];
    let weights = vec![1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0];
    let knots = vec![0.0, 0.5, 1.0];
    let mults = vec![3, 2, 3];
    let bottom = poles[0];
    let top = poles[poles.len() - 1];

    let spline: HCurve = Arc::new(Curve::BSpline(BSplineCurve::new_rational(
        poles, weights, knots, mults, 2, false, true,
    )?));
    let e_spline = MakeEdge::curve(&spline)?.edge()?.clone();
    let e_axis = MakeEdge::from_points(&top, &bottom)?.edge()?.clone();

    let wire_maker = MakeWire::from_edges(&[e_spline, e_axis])?;
    if !wire_maker.is_done() {
        return Err("the profile's two edges did not join into a wire".into());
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
