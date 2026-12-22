use crate::helpers::revolve;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, Ellipse, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const EQUATOR: f64 = 6.0;
const POLE: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    // Frame in xz plane: normal -y, x along +x (major axis), y = n x x = +z (minor axis).
    // Ellipse point: (EQUATOR cos u, 0, POLE sin u); x >= 0 for u in [-PI/2, PI/2].
    let frame = Ax2::new(gp::ORIGIN, Dir::new(0.0, -1.0, 0.0)?, gp::DX)?;
    let ellipse: HCurve = Arc::new(Curve::Ellipse(Ellipse::new(frame, EQUATOR, POLE)?));
    let south = Pnt::new(0.0, 0.0, -POLE);
    let north = Pnt::new(0.0, 0.0, POLE);
    let e_arc = MakeEdge::curve_points_params(&ellipse, &south, &north, -FRAC_PI_2, FRAC_PI_2)?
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
