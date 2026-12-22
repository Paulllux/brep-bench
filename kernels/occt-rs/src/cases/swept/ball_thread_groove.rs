use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepbuilder2::brep_lib::build_curve3d;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{Curve2d, HCurve2d, Line2d};
use occt_geom::{CylindricalSurface, GeomCurve, HSurface, Shape as Continuity, Surface};
use occt_gp::{Ax2, Ax3, Dir, Dir2d, Pnt, Pnt2d, D};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::f64::consts::TAU;
use std::sync::Arc;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const HELIX_RADIUS: f64 = 5.0;
const HELIX_START: f64 = -2.0;
const PITCH: f64 = 4.0;
const TURNS: f64 = 6.0;
const BALL_RADIUS: f64 = 1.0;

fn helix() -> Result<Edge, Refusal> {
    let frame = Ax3::from_pnt_d_d(Pnt::new(0.0, 0.0, HELIX_START), D::Z, D::X);
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        frame,
        HELIX_RADIUS,
    )?));
    let line: HCurve2d = Arc::new(Curve2d::Line(Line2d::from_pnt_dir(
        Pnt2d::new(0.0, 0.0),
        Dir2d::new(TAU, PITCH)?,
    )));
    let length = TURNS * TAU.hypot(PITCH);
    let edge = MakeEdge::pcurve_params(&line, &cyl, 0.0, length)?
        .edge()?
        .clone();
    build_curve3d(&edge, 1e-9, Continuity::C1, 14, 0)?;
    Ok(edge)
}

pub fn build() -> Result<Shape, Refusal> {
    let path = helix()?;
    let (Some(c3d), _, first, last) = bt::curve(&path) else {
        return Err("helix edge has no 3D curve".into());
    };
    let d1 = c3d.d1(first)?;
    let start = d1.p;
    let end = c3d.value(last)?;

    let section = circle_wire(Ax2::from_pnt_dir(start, Dir::from_vec(d1.d1)?), BALL_RADIUS)?;
    let spine = MakeWire::from_edges(&[path])?.wire()?.clone();
    let mut pipe = MakePipeShell::new(&spine);
    pipe.set_mode_frenet(false)?;
    pipe.set_tolerance(1e-8, 1e-8, 1e-6);
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle along the helix".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept tube did not close into a solid".into());
    }

    let mut rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    let pieces = [
        pipe.shape().clone(),
        sphere(start, BALL_RADIUS)?,
        sphere(end, BALL_RADIUS)?,
    ];
    for piece in &pieces {
        rod = cut(&rod, piece)?;
    }
    Ok(rod)
}
