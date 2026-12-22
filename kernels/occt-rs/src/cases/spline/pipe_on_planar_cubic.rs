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
    (12.0, -16.0, 0.0),
    (32.0, -16.0, 0.0),
    (44.0, 0.0, 0.0),
];
const PIPE_RADIUS: f64 = 20.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CONTROL.iter().map(|&(x, y, z)| Pnt::new(x, y, z)).collect();
    let bezier = BezierCurve::new(poles)?;
    let d1 = bezier.d1(bezier.first_parameter())?;
    let curve: HCurve = Arc::new(Curve::Bezier(bezier));
    let path_edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let spine = MakeWire::from_edges(&[path_edge])?.wire()?.clone();

    let section = circle_wire(Ax2::from_pnt_dir(d1.p, Dir::from_vec(d1.d1)?), PIPE_RADIUS)?;

    let mut pipe = MakePipeShell::new(&spine);
    pipe.set_mode_frenet(true)?;
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle along the curve".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept pipe did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
