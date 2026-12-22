use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepbuilder2::brep_lib::build_curve3d;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{Curve2d, HCurve2d, Line2d};
use occt_geom::{CylindricalSurface, GeomCurve, HSurface, Shape as Continuity, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Dir2d, Pnt2d};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::f64::consts::TAU;
use std::sync::Arc;

const HELIX_RADIUS: f64 = 10.0;
const PITCH: f64 = 5.0;
const TURNS: i32 = 40;
const PIPE_RADIUS: f64 = 1.0;
const SEGMENTS: i32 = 10 * TURNS;

fn helix() -> Result<Edge, Refusal> {
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        HELIX_RADIUS,
    )?));
    let line: HCurve2d = Arc::new(Curve2d::Line(Line2d::from_pnt_dir(
        Pnt2d::new(0.0, 0.0),
        Dir2d::new(TAU, PITCH)?,
    )));
    let length = (TURNS as f64) * TAU.hypot(PITCH);
    let edge = MakeEdge::pcurve_params(&line, &cyl, 0.0, length)?
        .edge()?
        .clone();
    build_curve3d(&edge, 1e-9, Continuity::C1, 14, SEGMENTS)?;
    Ok(edge)
}

pub fn build() -> Result<Shape, Refusal> {
    let path = helix()?;
    let (Some(c3d), _, first, _) = bt::curve(&path) else {
        return Err("helix edge has no 3D curve".into());
    };
    let d1 = c3d.d1(first)?;
    let section = circle_wire(Ax2::from_pnt_dir(d1.p, Dir::from_vec(d1.d1)?), PIPE_RADIUS)?;

    let spine = MakeWire::from_edges(&[path])?.wire()?.clone();
    let mut pipe = MakePipeShell::new(&spine);
    pipe.set_mode_frenet(true)?;
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle along the helix".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept pipe did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
