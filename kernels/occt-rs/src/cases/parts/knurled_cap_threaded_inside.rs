use crate::helpers::{circle_wire, common, cylinder, extrude, fuse, polygon_face, revolve};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::{build_curves3d, orient_closed_solid};
use occt_brepbuilder2::modifier::Transform;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{BezierCurve2d, Curve2d, HCurve2d};
use occt_geom::{Circle, Curve, CylindricalSurface, HCurve, HSurface, Plane, Shape as Cont, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, Pnt2d, Trsf, Vec3, D};
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{Edge, Shape, ShapeEnum, Shell, Wire};
use std::f64::consts::TAU;
use std::sync::Arc;

const INSIDE: f64 = 13.85;
const OUTSIDE: f64 = 14.75;
const HEIGHT: f64 = 11.6;
const PANEL: f64 = 1.2;
const SPANS: usize = 8;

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

fn knurl() -> Result<Shape, Refusal> {
    let teeth = 90usize;
    let peak = OUTSIDE + 0.3;
    let z0 = 1.0;
    let z1 = HEIGHT - 1.4;
    let step = TAU / teeth as f64;
    let at = |r: f64, a: f64| Pnt::new(r * a.cos(), r * a.sin(), z0);

    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, z0), D::Z, D::X),
        OUTSIDE,
    )?));
    let mut edges = Vec::with_capacity(teeth * 4);
    for k in 0..teeth {
        let a = step * k as f64;
        edges.push(
            MakeEdge::curve_params(&circ, a, a + 0.5 * step)?
                .edge()?
                .clone(),
        );
        let p0 = at(OUTSIDE, a + 0.5 * step);
        let p1 = at(peak, a + 0.625 * step);
        let p2 = at(peak, a + 0.875 * step);
        let p3 = at(OUTSIDE, a + step);
        edges.push(MakeEdge::from_points(&p0, &p1)?.edge()?.clone());
        edges.push(MakeEdge::from_points(&p1, &p2)?.edge()?.clone());
        edges.push(MakeEdge::from_points(&p2, &p3)?.edge()?.clone());
    }
    let outer_wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, z0),
        D::Z,
        D::X,
    ))));
    let mut mf = MakeFace::surface_wire(&plane, &outer_wire, true)?;
    let hole_wire = circle_wire(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, z0), D::NZ, D::X),
        OUTSIDE - 0.15,
    )?;
    mf.add(&hole_wire)?;
    let ring = mf.face_result()?.clone();
    extrude(ring.as_shape(), Vec3::new(0.0, 0.0, z1 - z0))
}

fn thread() -> Result<Shape, Refusal> {
    let pitch = 2.7;
    let crest = INSIDE - 1.05;
    let z0 = 2.0;
    let z1 = 8.8;
    let base = INSIDE + 0.25;
    let s3 = 3.0_f64.sqrt();
    let w = |r: f64| pitch / 4.0 + (r - crest) * 2.0 / s3;
    let z = z0 - pitch;
    let section = polygon_face(&[
        Pnt::new(base, 0.0, z - w(base) / 2.0),
        Pnt::new(crest, 0.0, z - w(crest) / 2.0),
        Pnt::new(crest, 0.0, z + w(crest) / 2.0),
        Pnt::new(base, 0.0, z + w(base) / 2.0),
    ])?;

    let stop = 360.0 * (z1 - z0 + 2.0 * pitch) / pitch;
    let mut ridge: Option<Shape> = None;
    for k in 0..SPANS {
        let a = stop * k as f64 / SPANS as f64;
        let b = stop * (k + 1) as f64 / SPANS as f64;
        let at_a = Transform::new(section.as_shape(), &threaded_trsf(pitch, a), true)?
            .shape()?
            .clone();
        let at_b = Transform::new(section.as_shape(), &threaded_trsf(pitch, b), true)?
            .shape()?
            .clone();
        let spine = thread_path(pitch, a, b)?;
        let piece = piped(&spine, &at_a, &at_b)?;
        ridge = Some(match ridge {
            None => piece,
            Some(acc) => fuse(&acc, &piece)?,
        });
    }
    let ridge = ridge.ok_or("no thread ridge built")?;
    let between = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, z0), gp::DZ),
        base + 1.0,
        z1 - z0,
    )?;
    common(&ridge, &between)
}

pub fn build() -> Result<Shape, Refusal> {
    let under = HEIGHT - PANEL;
    let outline = [
        Pnt::new(0.0, 0.0, under),
        Pnt::new(INSIDE, 0.0, under),
        Pnt::new(INSIDE, 0.0, 0.0),
        Pnt::new(OUTSIDE, 0.0, 0.0),
        Pnt::new(OUTSIDE, 0.0, HEIGHT),
        Pnt::new(0.0, 0.0, HEIGHT),
    ];
    let shell_face = polygon_face(&outline)?;
    let mut shell = revolve(shell_face.as_shape(), gp::OZ, TAU)?;
    if volume_properties(&shell, false, false)?.mass() < 0.0 {
        shell = shell.reversed();
    }
    let cap = fuse(&shell, &knurl()?)?;
    fuse(&cap, &thread()?)
}
