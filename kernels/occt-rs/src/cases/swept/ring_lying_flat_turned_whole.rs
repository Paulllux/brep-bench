//! A ring lying flat, turned a whole turn about a line beside it.

use crate::helpers::revolve;
use crate::sweep::outward;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const CENTRE_R: f64 = 8.0;
const RING: f64 = 3.0;
const TUBE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    // Turned a whole turn about Z, the ring at (8, 0, 0) sweeps a solid of revolution whose
    // meridional section in y = 0 is the stadium |z| <= 1 for 5 <= x <= 11 ended by semicircles
    // of radius 1 centered at (5, 0, 0) and (11, 0, 0).
    let inner_c = CENTRE_R - RING;
    let outer_c = CENTRE_R + RING;
    let p_in_bot = Pnt::new(inner_c, 0.0, -TUBE);
    let p_out_bot = Pnt::new(outer_c, 0.0, -TUBE);
    let p_out_top = Pnt::new(outer_c, 0.0, TUBE);
    let p_in_top = Pnt::new(inner_c, 0.0, TUBE);

    // Plane y = 0 with normal -Y, X = +X, Y = +Z (right-handed).
    let out_ax = Ax2::from_pnt_d_d(Pnt::new(outer_c, 0.0, 0.0), D::NY, D::X);
    let in_ax = Ax2::from_pnt_d_d(Pnt::new(inner_c, 0.0, 0.0), D::NY, D::X);
    let out_circ: HCurve = Arc::new(Curve::Circle(Circle::new(out_ax, TUBE)?));
    let in_circ: HCurve = Arc::new(Curve::Circle(Circle::new(in_ax, TUBE)?));

    let e_bot = MakeEdge::from_points(&p_in_bot, &p_out_bot)?.edge()?.clone();
    let e_out = MakeEdge::curve_points_params(&out_circ, &p_out_bot, &p_out_top, -0.5 * PI, 0.5 * PI)?
        .edge()?
        .clone();
    let e_top = MakeEdge::from_points(&p_out_top, &p_in_top)?.edge()?.clone();
    let e_in = MakeEdge::curve_points_params(&in_circ, &p_in_top, &p_in_bot, 0.5 * PI, 1.5 * PI)?
        .edge()?
        .clone();
    let wire = MakeWire::from_edges(&[e_bot, e_out, e_top, e_in])?.wire()?.clone();

    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let section = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let solid = revolve(section.as_shape(), gp::OZ, 2.0 * PI)?;
    outward(&solid)
}
