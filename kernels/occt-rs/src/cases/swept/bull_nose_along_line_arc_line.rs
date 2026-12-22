//! A bull-nose mill run along a line, an arc and a line.

use crate::helpers::{box_corners, revolve};
use crate::sweep::{cut_all, plane, shift, slid, turn, turned, SplitCut, SPAN};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const RADIUS: f64 = 2.0;
const ROUND: f64 = 0.5;
const BOTTOM: f64 = -1.5;
const TOP: f64 = 5.0;
const FIRST: (f64, f64, f64) = (20.0, 0.0, 0.0);
const PIVOT: (f64, f64) = (20.0, 10.0);
const LAST: (f64, f64, f64) = (0.0, 20.0, 0.0);

fn mill() -> Result<Shape, Refusal> {
    let flat = RADIUS - ROUND;
    let p0 = Pnt::new(0.0, 0.0, BOTTOM);
    let p1 = Pnt::new(flat, 0.0, BOTTOM);
    let p2 = Pnt::new(RADIUS, 0.0, BOTTOM + ROUND);
    let p3 = Pnt::new(RADIUS, 0.0, TOP);
    let p4 = Pnt::new(0.0, 0.0, TOP);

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
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let half = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    revolve(half.as_shape(), Ax1::from_d(D::Z), 2.0 * PI)
}

pub fn build() -> Result<Shape, Refusal> {
    // Rotate the axisymmetric mill 45 deg about its axis so its revolution seam stays clear of
    // both the x=const and y=const contact-splitting planes.
    let tool = turn(&mill()?, Ax1::from_d(D::Z), 45.0)?;
    let mut swept = slid(
        &tool,
        FIRST,
        &[SplitCut::from(plane((0.0, 0.0, 0.0), (1.0, 0.0, 0.0))?)],
    )?;
    let last_pos = (PIVOT.0 + 10.0, PIVOT.1, 0.0);
    let at_last = shift(&tool, last_pos)?;
    swept.extend(slid(
        &at_last,
        LAST,
        &[SplitCut::from(plane(last_pos, (0.0, 1.0, 0.0))?)],
    )?);
    let at_turn = shift(&tool, FIRST)?;
    let pivot = Ax1::from_pnt_d(Pnt::new(PIVOT.0, PIVOT.1, 0.0), D::Z);
    swept.extend(turned(
        &at_turn,
        pivot,
        90.0,
        &[SplitCut::from(plane(FIRST, (1.0, 0.0, 0.0))?)],
        SPAN,
    )?);
    let block = box_corners(Pnt::new(-10.0, -10.0, -10.0), Pnt::new(40.0, 40.0, 0.0))?;
    cut_all(&block, &swept)
}
