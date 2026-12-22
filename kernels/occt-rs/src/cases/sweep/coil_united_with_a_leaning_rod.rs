use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::{build_curve3d, orient_closed_solid};
use occt_brepbuilder2::modifier::Transform;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{BezierCurve2d, Curve2d, HCurve2d};
use occt_geom::{CylindricalSurface, HSurface, Shape as Continuity, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3};
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_shapeanalysis::shape_analysis::FreeBounds;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{Builder, Edge, Shape, ShapeEnum, Shell, Wire};
use std::f64::consts::TAU;
use std::sync::Arc;

const PITCH: f64 = 2.5;
const TURNS: usize = 2;
const SPAN: usize = 180;

fn risen(lead: f64, degrees: f64) -> f64 {
    lead * (degrees / 360.0)
}

fn threaded_motion(lead: f64, degrees: f64) -> Trsf {
    let mut rot = Trsf::new();
    rot.set_rotation(&gp::OZ, degrees.to_radians());
    let mut rise = Trsf::new();
    rise.set_translation(&Vec3::new(0.0, 0.0, risen(lead, degrees)));
    rise.multiplied(&rot)
}

fn thread_path(lead: f64, start: f64, stop: f64) -> Result<Wire, Refusal> {
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        1.0,
    )?));
    let a0 = start.to_radians();
    let a1 = stop.to_radians();
    let h0 = risen(lead, start);
    let h1 = risen(lead, stop);
    let slope = lead / TAU;
    let poles = vec![
        Pnt2d::new(a0, h0),
        Pnt2d::new(0.5 * (a0 + a1), h0 + slope * 0.5 * (a1 - a0)),
        Pnt2d::new(a1, h1),
    ];
    let c2d: HCurve2d = Arc::new(Curve2d::Bezier(BezierCurve2d::new(poles)?));
    let edge = MakeEdge::pcurve(&c2d, &cyl)?.edge()?.clone();
    build_curve3d(&edge, 1e-9, Continuity::C1, 14, 0)?;
    Ok(MakeWire::from_edges(&[edge])?.wire()?.clone())
}

fn make_compound(shapes: &[Shape]) -> Result<Shape, Refusal> {
    let comp = Builder.make_compound();
    for s in shapes {
        Builder.add(comp.as_shape(), s)?;
    }
    Ok(comp.into_shape())
}

fn outward(solid: Shape) -> Result<Shape, Refusal> {
    let vp = volume_properties(&solid, false, false)?;
    if vp.mass() < 0.0 {
        Ok(solid.reversed())
    } else {
        Ok(solid)
    }
}

fn piped(spine: &Wire, face_a: &Shape, face_b: &Shape) -> Result<Shape, Refusal> {
    let ex_edge = Explorer::find(spine.as_shape(), ShapeEnum::Edge);
    if !ex_edge.more() {
        return Err("thread path wire has no edge".into());
    }
    let first_edge = Edge::from_shape_unchecked(ex_edge.current().clone());
    let first_v = top_exp::first_vertex(&first_edge, false);

    let comp = make_compound(&[face_a.clone()])?;
    let fb = FreeBounds::from_shape_shared(&comp, false, false, false);
    let closed_wires = fb.get_closed_wires();

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    let mut ex_w = Explorer::find(closed_wires.as_shape(), ShapeEnum::Wire);
    while ex_w.more() {
        let mut pipe = MakePipeShell::new(spine);
        pipe.set_mode_binormal(&gp::DZ)?;
        pipe.set_tolerance(1e-8, 1e-8, 1e-6);
        pipe.add_at(ex_w.current(), &first_v, false, false)?;
        pipe.build()?;
        if !pipe.is_done() {
            return Err("MakePipeShell could not sweep the disk rim".into());
        }
        sewing.add(pipe.shape())?;
        ex_w.next();
    }
    sewing.add(face_a)?;
    sewing.add(face_b)?;
    sewing.perform()?;

    let sewed = sewing.sewed_shape();
    let mut ex_shell = Explorer::find(sewed, ShapeEnum::Shell);
    if !ex_shell.more() {
        return Err("the swept coil piece sewed into no shell".into());
    }
    let shell_shape = ex_shell.current().clone();
    ex_shell.next();
    if !bt::is_closed(&shell_shape) {
        return Err("the swept coil piece shell is not closed".into());
    }
    let shell = Shell::from_shape_unchecked(shell_shape);
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    outward(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let disk = circle_face(
        Ax2::from_pnt_dir(Pnt::new(7.0, 0.0, 0.75), Dir::new(0.0, 1.0, 0.0)?),
        0.5,
    )?;

    let mut coil: Option<Shape> = None;
    let spans = (360 * TURNS) / SPAN;
    for k in 0..spans {
        let a = (k * SPAN) as f64;
        let b = ((k + 1) * SPAN) as f64;
        let m_a = threaded_motion(PITCH, a);
        let m_b = threaded_motion(PITCH, b);
        let at_a = Transform::new(disk.as_shape(), &m_a, true)?.shape()?.clone();
        let at_b = Transform::new(disk.as_shape(), &m_b, true)?.shape()?.clone();
        let path = thread_path(PITCH, a, b)?;
        let piece = piped(&path, &at_a, &at_b)?;
        coil = match coil {
            None => Some(piece),
            Some(prev) => Some(fuse(&prev, &piece)?),
        };
    }
    let coil = coil.ok_or_else(|| Refusal("empty coil".into()))?;
    let rod = cylinder(
        Ax2::from_pnt_dir(Pnt::new(2.5, -6.5, 0.5), Dir::new(-1.0, 2.5, 1.0)?),
        2.0,
        15.0,
    )?;
    fuse(&coil, &rod)
}
