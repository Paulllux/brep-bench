use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, Ellipse, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt, D};
use occt_prim::revol::MakeRevol;
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const RADIUS: f64 = 0.05;
const HEIGHT: f64 = 0.1;
const ACROSS: f64 = 0.01;
const DOWN: f64 = 0.03;

pub fn build() -> Result<Shape, Refusal> {
    let centre = Pnt::new(RADIUS - ACROSS, 0.0, HEIGHT - DOWN);
    let frame = Ax2::new(centre, Dir::new(0.0, -1.0, 0.0)?, Dir::DZ)?;
    let el: HCurve = Arc::new(Curve::Ellipse(Ellipse::new(frame, DOWN, ACROSS)?));
    let quarter = MakeEdge::curve_params(&el, -FRAC_PI_2, 0.0)?.edge()?.clone();

    let e1 = MakeEdge::from_points(
        &Pnt::new(RADIUS - ACROSS, 0.0, HEIGHT),
        &Pnt::new(0.0, 0.0, HEIGHT),
    )?
    .edge()?
    .clone();
    let e2 = MakeEdge::from_points(&Pnt::new(0.0, 0.0, HEIGHT), &Pnt::new(0.0, 0.0, 0.0))?
        .edge()?
        .clone();
    let e3 = MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(RADIUS, 0.0, 0.0))?
        .edge()?
        .clone();
    let e4 = MakeEdge::from_points(
        &Pnt::new(RADIUS, 0.0, 0.0),
        &Pnt::new(RADIUS, 0.0, HEIGHT - DOWN),
    )?
    .edge()?
    .clone();

    let wire = MakeWire::from_edges(&[quarter, e1, e2, e3, e4])?
        .wire()?
        .clone();
    let xz_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        gp::ORIGIN,
        D::NY,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&xz_plane, &wire, true)?
        .face_result()?
        .clone();
    let rev = MakeRevol::full(face.as_shape(), &gp::OZ, true)?;
    Ok(rev.shape().clone())
}
