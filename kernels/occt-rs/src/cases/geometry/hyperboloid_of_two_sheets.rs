use crate::helpers::revolve;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, HCurve, HSurface, Hyperbola, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const A: f64 = 4.0;
const C: f64 = 3.0;
const H: f64 = 6.0;

pub fn build() -> Result<Shape, Refusal> {
    // Frame in xz plane: normal +y, x along +z, y = n x x = +x.
    // Hyperbola point: (A sinh u, 0, C cosh u).
    let frame = Ax2::new(gp::ORIGIN, gp::DY, gp::DZ)?;
    let branch: HCurve = Arc::new(Curve::Hyperbola(Hyperbola::new(frame, C, A)?));
    let u_rim = (H / C).acosh();
    let vertex = Pnt::new(0.0, 0.0, C);
    let rim = Pnt::new(A * (H * H / (C * C) - 1.0).sqrt(), 0.0, H);
    let top = Pnt::new(0.0, 0.0, H);
    let e_arc = MakeEdge::curve_points_params(&branch, &vertex, &rim, 0.0, u_rim)?
        .edge()?
        .clone();
    let e_top = MakeEdge::from_points(&rim, &top)?.edge()?.clone();
    let e_axis = MakeEdge::from_points(&top, &vertex)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e_arc, e_top, e_axis])?
        .wire()?
        .clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&frame))));
    let section = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    revolve(section.as_shape(), gp::OZ, 2.0 * PI)
}
