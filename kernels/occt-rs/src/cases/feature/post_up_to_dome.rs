use crate::helpers::{cylinder, fuse, revolve};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, D};
use occt_gprop::volume_properties;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const OUTER: f64 = 20.0;
const INNER: f64 = 18.0;
const PLATE: f64 = 2.0;
const POST: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    // Revolved section of the hollow dome + base plate in the xz half-plane (y = 0, x >= 0).
    let xz_ax = Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::NY, D::X);
    let c_outer: HCurve = Arc::new(Curve::Circle(Circle::new(xz_ax, OUTER)?));
    let c_inner: HCurve = Arc::new(Curve::Circle(Circle::new(xz_ax, INNER)?));

    let e0 = MakeEdge::from_points(&Pnt::new(0.0, 0.0, -PLATE), &Pnt::new(OUTER, 0.0, -PLATE))?
        .edge()?
        .clone();
    let e1 = MakeEdge::from_points(&Pnt::new(OUTER, 0.0, -PLATE), &Pnt::new(OUTER, 0.0, 0.0))?
        .edge()?
        .clone();
    let e2 = MakeEdge::curve_params(&c_outer, 0.0, FRAC_PI_2)?
        .edge()?
        .clone();
    let e3 = MakeEdge::from_points(&Pnt::new(0.0, 0.0, OUTER), &Pnt::new(0.0, 0.0, INNER))?
        .edge()?
        .clone();
    let e4 = MakeEdge::curve_params(&c_inner, 0.0, FRAC_PI_2)?
        .edge()?
        .clone();
    let e5 = MakeEdge::from_points(&Pnt::new(INNER, 0.0, 0.0), &Pnt::new(0.0, 0.0, 0.0))?
        .edge()?
        .clone();
    let e6 = MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(0.0, 0.0, -PLATE))?
        .edge()?
        .clone();

    let wire = MakeWire::from_edges(&[e0, e1, e2, e3, e4, e5, e6])?
        .wire()?
        .clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&xz_ax))));
    let section = MakeFace::surface_wire(&plane, &wire, true)?
        .face_result()?
        .clone();
    let mut dome = revolve(section.as_shape(), gp::OZ, TAU)?;
    if volume_properties(&dome, false, false)?.mass() < 0.0 {
        dome = dome.reversed();
    }

    // Post extends from inside the plate (z = -1) to inside the dome wall (z = 19).
    let post = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ),
        POST,
        20.0,
    )?;
    fuse(&dome, &post)
}
