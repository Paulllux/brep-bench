use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_geom::{BezierCurve, Curve, GeomCurve, HCurve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;
use std::sync::Arc;

const CONTROL: [(f64, f64, f64); 4] = [
    (0.0, 0.0, 0.0),
    (10.0, 0.0, 0.0),
    (20.0, 20.0, 0.0),
    (30.0, 20.0, 0.0),
];
const BALL_RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CONTROL.iter().map(|&(x, y, z)| Pnt::new(x, y, z)).collect();
    let bezier = BezierCurve::new(poles)?;
    let d1 = bezier.d1(bezier.first_parameter())?;
    let start = d1.p;
    let end = bezier.value(bezier.last_parameter())?;

    let curve: HCurve = Arc::new(Curve::Bezier(bezier));
    let path_edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let spine = MakeWire::from_edges(&[path_edge])?.wire()?.clone();

    let section = circle_wire(Ax2::from_pnt_dir(start, Dir::from_vec(d1.d1)?), BALL_RADIUS)?;

    let mut pipe = MakePipeShell::new(&spine);
    // Corrected Frenet: the cubic has an inflection point where Frenet would flip.
    pipe.set_mode_frenet(false)?;
    pipe.set_tolerance(1e-8, 1e-8, 1e-6);
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle along the curve".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept tube did not close into a solid".into());
    }

    let mut block = box_corners(Pnt::new(-6.0, -6.0, -8.0), Pnt::new(36.0, 26.0, 0.0))?;
    let pieces = [
        pipe.shape().clone(),
        sphere(start, BALL_RADIUS)?,
        sphere(end, BALL_RADIUS)?,
    ];
    for piece in &pieces {
        block = cut(&block, piece)?;
    }
    Ok(block)
}
