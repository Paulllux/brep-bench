use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, TAU};
use std::sync::Arc;

const RADIUS: f64 = 10.0;
const HALF_ANGLE: f64 = FRAC_PI_4; // 45 degrees
const TURN: f64 = FRAC_PI_3; // 60 degrees

fn sector() -> Result<Shape, Refusal> {
    let apex = Pnt::new(0.0, 0.0, 0.0);
    let rim = Pnt::new(RADIUS * HALF_ANGLE.sin(), 0.0, RADIUS * HALF_ANGLE.cos());
    let top = Pnt::new(0.0, 0.0, RADIUS);

    // Circle in the xz plane: Vx = +X, Vy = +Z, N = -Y, so P(u) = (R cos u, 0, R sin u).
    let xz_ax = Ax2::from_pnt_d_d(apex, D::NY, D::X);
    let arc_curve: HCurve = Arc::new(Curve::Circle(Circle::new(xz_ax, RADIUS)?));

    let e_ruling = MakeEdge::from_points(&apex, &rim)?.edge()?.clone();
    let e_arc = MakeEdge::curve_params(&arc_curve, FRAC_PI_2 - HALF_ANGLE, FRAC_PI_2)?
        .edge()?
        .clone();
    let e_axis = MakeEdge::from_points(&top, &apex)?.edge()?.clone();

    let wire = MakeWire::from_edges(&[e_ruling, e_arc, e_axis])?
        .wire()?
        .clone();
    let xz_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&xz_ax))));
    let section = MakeFace::surface_wire(&xz_plane, &wire, true)?
        .face_result()?
        .clone();
    revolve(section.as_shape(), gp::OZ, TAU)
}

pub fn build() -> Result<Shape, Refusal> {
    let first = sector()?;
    let second = rotate(&first, gp::OY, TURN)?;
    common(&first, &second)
}
