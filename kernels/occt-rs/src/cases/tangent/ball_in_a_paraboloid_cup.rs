use crate::helpers::{fuse, revolve, sphere};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, HCurve, HSurface, Parabola, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const FOCAL: f64 = 2.5;
const TOP: f64 = 5.0;
const RADIUS: f64 = 5.0;

fn cup() -> Result<Shape, Refusal> {
    // Frame in xz plane: normal +y, x along +z, y = n x x = +x.
    // Parabola point: (u, 0, u^2 / (4 * FOCAL)).
    let frame = Ax2::new(gp::ORIGIN, gp::DY, gp::DZ)?;
    let parab: HCurve = Arc::new(Curve::Parabola(Parabola::new(frame, FOCAL)?));
    let u_rim = (4.0 * FOCAL * TOP).sqrt();
    let vertex = Pnt::new(0.0, 0.0, 0.0);
    let rim = Pnt::new(u_rim, 0.0, TOP);
    let top = Pnt::new(0.0, 0.0, TOP);
    let e_arc = MakeEdge::curve_points_params(&parab, &vertex, &rim, 0.0, u_rim)?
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

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, RADIUS), RADIUS)?;
    fuse(&cup()?, &ball)
}
