use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepbuilder2::brep_lib::build_curves3d;
use occt_brepfill::api::MakePipeShell;
use occt_brepfill::TypeOfContact;
use occt_geom::geom2d::{Curve2d, HCurve2d, Line2d};
use occt_geom::{ConicalSurface, HSurface, Shape as GeomShape, Surface};
use occt_geomfill::law::{LawFunc, LawLinear};
use occt_gp::{Ax3, Dir2d, Pnt, Pnt2d, D};
use occt_topo::{Shape, Wire};
use std::f64::consts::{FRAC_PI_4, PI, SQRT_2};
use std::sync::Arc;

const HEIGHT: f64 = 40.0;
const HALF_START: f64 = 15.0;
const HALF_END: f64 = 5.0;
const TURN: f64 = PI;

fn spiral() -> Result<Wire, Refusal> {
    let slope = (HALF_END - HALF_START) * SQRT_2 / HEIGHT;
    let angle = slope.atan();
    let cone: HSurface = Arc::new(Surface::Cone(ConicalSurface::new(
        Ax3::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X),
        angle,
        HALF_START * SQRT_2,
    )?));
    let du = TURN / HEIGHT;
    let dv = 1.0 / angle.cos();
    let run = du.hypot(dv);
    let line: HCurve2d = Arc::new(Curve2d::Line(Line2d::from_pnt_dir(
        Pnt2d::new(FRAC_PI_4, 0.0),
        Dir2d::new(du, dv)?,
    )));
    let edge = MakeEdge::pcurve_params(&line, &cone, 0.0, HEIGHT * run)?
        .edge()?
        .clone();
    build_curves3d(edge.as_shape(), 1e-9, GeomShape::C2, 14, 0)?;
    Ok(MakeWire::from_edges(&[edge])?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let h = HALF_START;
    let foot = polygon_wire(&[
        Pnt::new(h, h, 0.0),
        Pnt::new(-h, h, 0.0),
        Pnt::new(-h, -h, 0.0),
        Pnt::new(h, -h, 0.0),
    ])?;
    let axis_edge = MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(0.0, 0.0, HEIGHT))?
        .edge()?
        .clone();
    let axis = MakeWire::from_edges(&[axis_edge])?.wire()?.clone();

    let taper = LawFunc::from_linear(LawLinear::with_values(
        0.0,
        1.0,
        HEIGHT,
        HALF_END / HALF_START,
    ));
    let mut pipe = MakePipeShell::new(&axis);
    pipe.set_mode_auxiliary_spine(&spiral()?, false, TypeOfContact::NoContact)?;
    pipe.set_law(foot.as_shape(), taper, false, false)?;
    pipe.set_tolerance(1e-7, 1e-7, 1e-6);
    pipe.set_max_degree(14);
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the square along its guide".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept square did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
