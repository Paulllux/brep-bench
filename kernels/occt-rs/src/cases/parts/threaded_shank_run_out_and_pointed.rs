use crate::helpers::{common, fuse, polygon_face, revolve};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::{build_curves3d, orient_closed_solid};
use occt_brepbuilder2::modifier::Transform;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{BezierCurve2d, Curve2d, HCurve2d};
use occt_geom::{CylindricalSurface, HSurface, Shape as Cont, Surface};
use occt_gp::{gp, Ax3, Pnt, Pnt2d, Trsf, Vec3};
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{Edge, Shape, ShapeEnum, Shell, Wire};
use std::f64::consts::TAU;
use std::sync::Arc;

const PITCH: f64 = 1.0;
const LENGTH: f64 = 16.0;
const MAJOR: f64 = 3.0;
const TOP: f64 = 0.5;
const RUNOUT: f64 = 2.5;
const SPANS: usize = 36;

fn threaded_trsf(pitch: f64, deg: f64) -> Trsf {
    let rot = Trsf::rotation(&gp::OZ, deg.to_radians());
    let rise = Trsf::translation(&Vec3::new(0.0, 0.0, pitch * deg / 360.0));
    rise.multiplied(&rot)
}

fn thread_path(pitch: f64, start_deg: f64, stop_deg: f64) -> Result<Wire, Refusal> {
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        1.0,
    )?));
    let a0 = start_deg.to_radians();
    let a1 = stop_deg.to_radians();
    let h0 = pitch * start_deg / 360.0;
    let h1 = pitch * stop_deg / 360.0;
    let slope = pitch / TAU;
    let bez = BezierCurve2d::new(vec![
        Pnt2d::new(a0, h0),
        Pnt2d::new(0.5 * (a0 + a1), h0 + slope * 0.5 * (a1 - a0)),
        Pnt2d::new(a1, h1),
    ])?;
    let c2d: HCurve2d = Arc::new(Curve2d::Bezier(bez));
    let edge = MakeEdge::pcurve(&c2d, &cyl)?.edge()?.clone();
    build_curves3d(edge.as_shape(), 1e-9, Cont::C1, 14, 0)?;
    Ok(MakeWire::from_edges(&[edge])?.wire()?.clone())
}

fn piped(spine: &Wire, at_a: &Shape, at_b: &Shape) -> Result<Shape, Refusal> {
    let ex_e = Explorer::find(spine.as_shape(), ShapeEnum::Edge);
    if !ex_e.more() {
        return Err("thread spine wire has no edge".into());
    }
    let spine_edge = Edge::from_shape_unchecked(ex_e.current().clone());
    let v0 = top_exp::first_vertex(&spine_edge, false);

    let ex_w = Explorer::find(at_a, ShapeEnum::Wire);
    if !ex_w.more() {
        return Err("thread section face has no wire".into());
    }
    let rim = Wire::from_shape_unchecked(ex_w.current().clone());

    let mut pipe = MakePipeShell::new(spine);
    pipe.set_mode_binormal(&gp::DZ)?;
    pipe.set_tolerance(1e-8, 1e-8, 1e-6);
    pipe.add_at(rim.as_shape(), &v0, false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the thread ridge".into());
    }

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    sewing.add(pipe.shape())?;
    sewing.add(at_a)?;
    sewing.add(at_b)?;
    sewing.perform()?;
    let ex_sh = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex_sh.more() {
        return Err("Sewing made no shell for thread ridge piece".into());
    }
    let shell = Shell::from_shape_unchecked(ex_sh.current().clone());
    if !bt::is_closed(shell.as_shape()) {
        return Err("Sewing did not close thread ridge shell".into());
    }
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    let mut shape = solid.into_shape();
    if volume_properties(&shape, false, false)?.mass() < 0.0 {
        shape = shape.reversed();
    }
    Ok(shape)
}

fn turned(outline: &[(f64, f64)]) -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = outline.iter().map(|&(r, z)| Pnt::new(r, 0.0, z)).collect();
    let face = polygon_face(&pts)?;
    let mut solid = revolve(face.as_shape(), gp::OZ, TAU)?;
    if volume_properties(&solid, false, false)?.mass() < 0.0 {
        solid = solid.reversed();
    }
    Ok(solid)
}

pub fn build() -> Result<Shape, Refusal> {
    let s3 = 3.0_f64.sqrt();
    let minor = MAJOR - 5.0 / 16.0 * s3 * PITCH;
    let tip = minor - 0.2;
    let shank = turned(&[
        (0.0, 0.0),
        (MAJOR, 0.0),
        (MAJOR, TOP),
        (minor, TOP + RUNOUT),
        (minor, LENGTH - (minor - tip)),
        (tip, LENGTH),
        (0.0, LENGTH),
    ])?;

    let w = |r: f64| PITCH / 8.0 + (MAJOR - r) * 2.0 / s3;
    let base = minor - 0.1 * PITCH;
    let z = TOP - PITCH;
    let section = polygon_face(&[
        Pnt::new(base, 0.0, z - w(base) / 2.0),
        Pnt::new(MAJOR, 0.0, z - w(MAJOR) / 2.0),
        Pnt::new(MAJOR, 0.0, z + w(MAJOR) / 2.0),
        Pnt::new(base, 0.0, z + w(base) / 2.0),
    ])?;

    let stop = 360.0 * (LENGTH - TOP + 2.0 * PITCH) / PITCH;
    let mut ridge: Option<Shape> = None;
    for k in 0..SPANS {
        let a = stop * k as f64 / SPANS as f64;
        let b = stop * (k + 1) as f64 / SPANS as f64;
        let at_a = Transform::new(section.as_shape(), &threaded_trsf(PITCH, a), true)?
            .shape()?
            .clone();
        let at_b = Transform::new(section.as_shape(), &threaded_trsf(PITCH, b), true)?
            .shape()?
            .clone();
        let spine = thread_path(PITCH, a, b)?;
        let piece = piped(&spine, &at_a, &at_b)?;
        ridge = Some(match ridge {
            None => piece,
            Some(acc) => fuse(&acc, &piece)?,
        });
    }
    let ridge = ridge.ok_or("no thread ridge built")?;
    let point = turned(&[
        (0.0, TOP),
        (MAJOR + 1.0, TOP),
        (MAJOR + 1.0, LENGTH - (MAJOR + 1.0 - tip)),
        (tip, LENGTH),
        (0.0, LENGTH),
    ])?;
    let ridge = common(&ridge, &point)?;
    fuse(&shank, &ridge)
}
