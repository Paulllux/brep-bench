use crate::helpers::{cylinder, fuse, revolve};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, D};
use occt_gprop::volume_properties;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const TUBE: f64 = 20.0;
const BEND: f64 = 18.0;
const LEG: f64 = 40.0;

pub fn build() -> Result<Shape, Refusal> {
    let h = (TUBE * TUBE - BEND * BEND).sqrt();
    // Circle in x = 0 plane: N = +X, Vx = +Y, Vy = +Z,
    // so P(u) = (0, TUBE * cos u, BEND + TUBE * sin u).
    let circ_ax = Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, BEND), D::X, D::Y);
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(circ_ax, TUBE)?));
    let u_top = (-BEND).atan2(h);
    let u_bot = (-BEND).atan2(-h) + TAU;

    let top = Pnt::new(0.0, h, 0.0);
    let bottom = Pnt::new(0.0, -h, 0.0);
    let e_arc = MakeEdge::curve_params(&circ, u_top, u_bot)?.edge()?.clone();
    let e_chord = MakeEdge::from_points(&bottom, &top)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e_arc, e_chord])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&circ_ax))));
    let disk = MakeFace::surface_wire(&plane, &wire, true)?.face_result()?.clone();

    let mut turn = revolve(disk.as_shape(), gp::OY, FRAC_PI_2)?;
    if volume_properties(&turn, false, false)?.mass() < 0.0 {
        turn = turn.reversed();
    }

    let leg_x = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-LEG, 0.0, BEND), gp::DX),
        TUBE,
        LEG,
    )?;
    let leg_z = cylinder(
        Ax2::from_pnt_dir(Pnt::new(BEND, 0.0, -LEG), gp::DZ),
        TUBE,
        LEG,
    )?;
    let body = fuse(&turn, &leg_x)?;
    fuse(&body, &leg_z)
}
