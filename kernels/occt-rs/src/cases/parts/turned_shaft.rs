use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const ROUND: f64 = 4.0;
const ROUND_CENTRE: (f64, f64) = (16.0, 64.0);

fn xz(x: f64, z: f64) -> Pnt {
    Pnt::new(x, 0.0, z)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut edges = Vec::with_capacity(7);
    for &(a, b) in &[
        ((0.0, 0.0), (20.0, 0.0)),
        ((20.0, 0.0), (20.0, 60.0)),
        ((20.0, 60.0), (16.0, 60.0)),
    ] {
        edges.push(MakeEdge::from_points(&xz(a.0, a.1), &xz(b.0, b.1))?.edge()?.clone());
    }

    // Quarter circle of radius 4 centred at (16, 64), from (16, 60) to (12, 64),
    // bulging toward (12, 60): Ax2 with normal +Y and X = -Z has Y = -X,
    // so u = 0 is (16, 60), u = pi/4 is (16 - 2*sqrt(2), 64 - 2*sqrt(2)), u = pi/2 is (12, 64).
    let arc_ax = Ax2::new(
        xz(ROUND_CENTRE.0, ROUND_CENTRE.1),
        Dir::DY,
        Dir::new(0.0, 0.0, -1.0)?,
    )?;
    let arc_curve = Arc::new(Curve::Circle(Circle::new(arc_ax, ROUND)?));
    edges.push(MakeEdge::curve_params(&arc_curve, 0.0, FRAC_PI_2)?.edge()?.clone());

    for &(a, b) in &[
        ((12.0, 64.0), (12.0, 160.0)),
        ((12.0, 160.0), (0.0, 160.0)),
        ((0.0, 160.0), (0.0, 0.0)),
    ] {
        edges.push(MakeEdge::from_points(&xz(a.0, a.1), &xz(b.0, b.1))?.edge()?.clone());
    }

    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let plane = Arc::new(Surface::Plane(Plane::from_pnt_dir(
        Pnt::new(0.0, 0.0, 0.0),
        Dir::DY,
    )));
    let section = MakeFace::surface_wire(&plane, &wire, true)?.face_result()?.clone();
    revolve(
        section.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ),
        2.0 * PI,
    )
}
