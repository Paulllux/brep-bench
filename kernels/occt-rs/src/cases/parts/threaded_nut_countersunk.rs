use crate::helpers::{common, cone, cut, cylinder, extrude, fuse, polygon_face};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::{build_curves3d, orient_closed_solid};
use occt_brepbuilder2::modifier::Transform;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{BezierCurve2d, Curve2d, HCurve2d};
use occt_geom::{CylindricalSurface, HSurface, Shape as Cont, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3};
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{Edge, Shape, ShapeEnum, Shell, Wire};
use std::f64::consts::{FRAC_PI_3, TAU};
use std::sync::Arc;

const HEIGHT: f64 = 5.2;
const PITCH: f64 = 1.0;
const BORE: f64 = 3.0;
const SINK: f64 = 3.24;
const SPANS: usize = 16;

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

fn ridge() -> Result<Shape, Refusal> {
    let s3 = 3.0_f64.sqrt();
    let minor = BORE - 5.0 / 16.0 * s3 * PITCH;
    let base = BORE + 0.1 * PITCH;
    let w = |r: f64| PITCH / 4.0 + (r - minor) * 2.0 / s3;
    let z = -PITCH;
    let section = polygon_face(&[
        Pnt::new(base, 0.0, z - w(base) / 2.0),
        Pnt::new(minor, 0.0, z - w(minor) / 2.0),
        Pnt::new(minor, 0.0, z + w(minor) / 2.0),
        Pnt::new(base, 0.0, z + w(base) / 2.0),
    ])?;

    let stop = 360.0 * (HEIGHT + 2.0 * PITCH) / PITCH;
    let mut swept: Option<Shape> = None;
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
        swept = Some(match swept {
            None => piece,
            Some(acc) => fuse(&acc, &piece)?,
        });
    }
    let swept = swept.ok_or("no thread ridge built")?;
    let between = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ),
        base + 1.0,
        HEIGHT,
    )?;
    common(&swept, &between)
}

fn countersink(face_z: f64, out: f64) -> Result<Shape, Refusal> {
    let t = FRAC_PI_3.tan();
    let depth = SINK / t;
    let ax = Ax2::from_pnt_dir(
        Pnt::new(0.0, 0.0, face_z - out * depth),
        Dir::new(0.0, 0.0, out)?,
    );
    cone(ax, 0.0, SINK + t, depth + 1.0)
}

pub fn build() -> Result<Shape, Refusal> {
    let rc = 10.0 / 3.0_f64.sqrt();
    let hex_pts: Vec<Pnt> = (0..6)
        .map(|i| {
            let a = FRAC_PI_3 * i as f64;
            Pnt::new(rc * a.cos(), rc * a.sin(), 0.0)
        })
        .collect();
    let hexagon = polygon_face(&hex_pts)?;
    let body = extrude(hexagon.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ),
        BORE,
        HEIGHT + 2.0,
    )?;
    let mut nut = cut(&body, &drill)?;
    nut = fuse(&nut, &ridge()?)?;
    for &(face_z, out) in &[(HEIGHT, 1.0), (0.0, -1.0)] {
        nut = cut(&nut, &countersink(face_z, out)?)?;
    }
    Ok(nut)
}
