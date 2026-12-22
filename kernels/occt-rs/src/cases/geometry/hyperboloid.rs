use crate::helpers::revolve;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, HCurve, HSurface, Hyperbola, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const A: f64 = 4.0;
const C: f64 = 6.0;
const H: f64 = 6.0;

pub fn build() -> Result<Shape, Refusal> {
    // Frame in xz plane: normal -y, x along +x, y = n x x = +z.
    // Hyperbola point: (A cosh u, 0, C sinh u).
    let frame = Ax2::new(gp::ORIGIN, Dir::new(0.0, -1.0, 0.0)?, gp::DX)?;
    let branch: HCurve = Arc::new(Curve::Hyperbola(Hyperbola::new(frame, A, C)?));
    let u_high = (H / C).asinh();
    let u_low = -u_high;
    let rim = A * (1.0 + H * H / (C * C)).sqrt();
    let low = Pnt::new(rim, 0.0, -H);
    let high = Pnt::new(rim, 0.0, H);
    let top = Pnt::new(0.0, 0.0, H);
    let bottom = Pnt::new(0.0, 0.0, -H);
    let e_arc = MakeEdge::curve_points_params(&branch, &low, &high, u_low, u_high)?
        .edge()?
        .clone();
    let e_top = MakeEdge::from_points(&high, &top)?.edge()?.clone();
    let e_axis = MakeEdge::from_points(&top, &bottom)?.edge()?.clone();
    let e_bot = MakeEdge::from_points(&bottom, &low)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e_arc, e_top, e_axis, e_bot])?
        .wire()?
        .clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&frame))));
    let section = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    revolve(section.as_shape(), gp::OZ, 2.0 * PI)
}
