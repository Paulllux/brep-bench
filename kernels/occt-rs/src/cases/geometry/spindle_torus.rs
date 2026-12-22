use crate::helpers::revolve;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const MAJOR: f64 = 3.0;
const MINOR: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let pole = (MINOR * MINOR - MAJOR * MAJOR).sqrt();
    let frame = Ax2::new(
        Pnt::new(MAJOR, 0.0, 0.0),
        Dir::new(0.0, -1.0, 0.0)?,
        gp::DX,
    )?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(frame, MINOR)?));
    let alpha = pole.atan2(-MAJOR);
    let south = Pnt::new(0.0, 0.0, -pole);
    let north = Pnt::new(0.0, 0.0, pole);
    let e_arc = MakeEdge::curve_points_params(&circ, &south, &north, -alpha, alpha)?
        .edge()?
        .clone();
    let e_axis = MakeEdge::from_points(&north, &south)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e_arc, e_axis])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&frame))));
    let section = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    revolve(section.as_shape(), gp::OZ, 2.0 * PI)
}
