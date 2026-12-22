use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepbuilder2::brep_lib::build_curves3d;
use occt_brepfill::api::MakePipeShell;
use occt_brepfill::TypeOfContact;
use occt_geom::geom2d::{Curve2d, HCurve2d, Line2d};
use occt_geom::{CylindricalSurface, HSurface, Shape as GeomShape, Surface};
use occt_gp::{Ax3, Dir2d, Pnt, Pnt2d, D};
use occt_topo::{Shape, Wire};
use std::f64::consts::TAU;
use std::sync::Arc;

const HEIGHT: f64 = 60.0;
const HALF_LENGTH: f64 = 20.0;
const HALF_WIDTH: f64 = 0.2;
const TURN: f64 = TAU;

fn helix() -> Result<Wire, Refusal> {
    let radius = HALF_LENGTH.hypot(HALF_WIDTH);
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X),
        radius,
    )?));
    let du = TURN / HEIGHT;
    let dv = 1.0;
    let line: HCurve2d = Arc::new(Curve2d::Line(Line2d::from_pnt_dir(
        Pnt2d::new(HALF_WIDTH.atan2(HALF_LENGTH), 0.0),
        Dir2d::new(du, dv)?,
    )));
    let edge = MakeEdge::pcurve_params(&line, &cyl, 0.0, HEIGHT * du.hypot(dv))?
        .edge()?
        .clone();
    build_curves3d(edge.as_shape(), 1e-9, GeomShape::C2, 14, 0)?;
    Ok(MakeWire::from_edges(&[edge])?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let (a, b) = (HALF_LENGTH, HALF_WIDTH);
    let foot = polygon_wire(&[
        Pnt::new(a, b, 0.0),
        Pnt::new(-a, b, 0.0),
        Pnt::new(-a, -b, 0.0),
        Pnt::new(a, -b, 0.0),
    ])?;
    let axis_edge = MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(0.0, 0.0, HEIGHT))?
        .edge()?
        .clone();
    let axis = MakeWire::from_edges(&[axis_edge])?.wire()?.clone();

    let mut pipe = MakePipeShell::new(&axis);
    pipe.set_mode_auxiliary_spine(&helix()?, false, TypeOfContact::NoContact)?;
    pipe.add(foot.as_shape(), false, false)?;
    pipe.set_tolerance(1e-7, 1e-7, 1e-6);
    pipe.set_max_degree(14);
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the rectangle along its guide".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept rectangle did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
