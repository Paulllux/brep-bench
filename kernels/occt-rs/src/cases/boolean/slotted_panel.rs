use crate::helpers::{box_corners, cut, extrude};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Pnt, Vec3, D};
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

fn slot(x: f64, y: f64) -> Result<Shape, Refusal> {
    let at = |u: f64, v: f64| Pnt::new(x + u, y + v, -1.0);
    let e0 = MakeEdge::from_points(&at(-4.0, -2.0), &at(4.0, -2.0))?
        .edge()?
        .clone();
    let right_c: HCurve = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_d_d(at(4.0, 0.0), D::Z, D::X),
        2.0,
    )?));
    let e1 = MakeEdge::curve_params(&right_c, -FRAC_PI_2, FRAC_PI_2)?
        .edge()?
        .clone();
    let e2 = MakeEdge::from_points(&at(4.0, 2.0), &at(-4.0, 2.0))?
        .edge()?
        .clone();
    let left_c: HCurve = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_d_d(at(-4.0, 0.0), D::Z, D::X),
        2.0,
    )?));
    let e3 = MakeEdge::curve_params(&left_c, FRAC_PI_2, 3.0 * FRAC_PI_2)?
        .edge()?
        .clone();

    let wire = MakeWire::from_edges(&[e0, e1, e2, e3])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, -1.0),
        D::Z,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    extrude(face.as_shape(), Vec3::new(0.0, 0.0, 5.0))
}

pub fn build() -> Result<Shape, Refusal> {
    let mut panel = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(200.0, 120.0, 3.0))?;
    for i in 0..12 {
        for j in 0..9 {
            let s = slot(12.0 + 16.0 * i as f64, 12.0 + 12.0 * j as f64)?;
            panel = cut(&panel, &s)?;
        }
    }
    Ok(panel)
}
