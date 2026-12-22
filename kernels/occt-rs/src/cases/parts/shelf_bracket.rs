use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const ROUND: f64 = 8.0;
const ROUND_CENTRE: (f64, f64) = (28.0, 92.0);
const NEAR: f64 = -5.0;
const FAR: f64 = 5.0;

fn xz(x: f64, z: f64) -> Pnt {
    Pnt::new(x, NEAR, z)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut edges = Vec::with_capacity(7);
    edges.push(MakeEdge::from_points(&xz(0.0, 0.0), &xz(20.0, 0.0))?.edge()?.clone());
    edges.push(MakeEdge::from_points(&xz(20.0, 0.0), &xz(20.0, 92.0))?.edge()?.clone());

    // Quarter circle of radius 8 centred at (28, 92), from (20, 92) to (28, 100),
    // bulging toward (20, 100): Ax2 with normal +Y and X = -X has Y = +Z,
    // so u = 0 is (20, 92), u = pi/4 is (28 - 4*sqrt(2), 92 + 4*sqrt(2)), u = pi/2 is (28, 100).
    let arc_ax = Ax2::new(
        xz(ROUND_CENTRE.0, ROUND_CENTRE.1),
        Dir::DY,
        Dir::new(-1.0, 0.0, 0.0)?,
    )?;
    let arc_curve = Arc::new(Curve::Circle(Circle::new(arc_ax, ROUND)?));
    edges.push(MakeEdge::curve_params(&arc_curve, 0.0, FRAC_PI_2)?.edge()?.clone());

    for &(a, b) in &[
        ((28.0, 100.0), (100.0, 100.0)),
        ((100.0, 100.0), (100.0, 120.0)),
        ((100.0, 120.0), (0.0, 120.0)),
        ((0.0, 120.0), (0.0, 0.0)),
    ] {
        edges.push(MakeEdge::from_points(&xz(a.0, a.1), &xz(b.0, b.1))?.edge()?.clone());
    }

    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let plane = Arc::new(Surface::Plane(Plane::from_pnt_dir(
        Pnt::new(0.0, NEAR, 0.0),
        Dir::DY,
    )));
    let outline = MakeFace::surface_wire(&plane, &wire, true)?.face_result()?.clone();
    extrude(outline.as_shape(), Vec3::new(0.0, FAR - NEAR, 0.0))
}
