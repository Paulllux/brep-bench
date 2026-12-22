//! A bull-nose mill swung partway into a curved block.

use crate::helpers::revolve;
use crate::sweep::{cut_all, plane, ring_sector, turn, turned, SplitCut, SPAN};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const AXIS: f64 = 10.0;
const RADIUS: f64 = 1.0;
const ROUND: f64 = 0.3;
const BOTTOM: f64 = -0.5;
const TOP: f64 = 0.5;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

fn mill() -> Result<Shape, Refusal> {
    let flat = AXIS + RADIUS - ROUND;
    let p0 = Pnt::new(AXIS, 0.0, BOTTOM);
    let p1 = Pnt::new(flat, 0.0, BOTTOM);
    let p2 = Pnt::new(AXIS + RADIUS, 0.0, BOTTOM + ROUND);
    let p3 = Pnt::new(AXIS + RADIUS, 0.0, TOP);
    let p4 = Pnt::new(AXIS, 0.0, TOP);

    let circ_ax = Ax2::from_pnt_d_d(Pnt::new(flat, 0.0, BOTTOM + ROUND), D::NY, D::X);
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(circ_ax, ROUND)?));
    let e0 = MakeEdge::from_points(&p0, &p1)?.edge()?.clone();
    let e1 = MakeEdge::curve_points_params(&circ, &p1, &p2, 1.5 * PI, 2.0 * PI)?
        .edge()?
        .clone();
    let e2 = MakeEdge::from_points(&p2, &p3)?.edge()?.clone();
    let e3 = MakeEdge::from_points(&p3, &p4)?.edge()?.clone();
    let e4 = MakeEdge::from_points(&p4, &p0)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e0, e1, e2, e3, e4])?.wire()?.clone();

    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(AXIS, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let half = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    revolve(
        half.as_shape(),
        Ax1::from_pnt_d(Pnt::new(AXIS, 0.0, 0.0), D::Z),
        2.0 * PI,
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::from_d(D::Z);
    let tool = turn(&mill()?, oz, START)?;
    let through_axes = turn(&plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?, oz, START)?;
    let swept = turned(&tool, oz, STOP - START, &[SplitCut::from(through_axes)], SPAN)?;
    cut_all(&ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?, &swept)
}
