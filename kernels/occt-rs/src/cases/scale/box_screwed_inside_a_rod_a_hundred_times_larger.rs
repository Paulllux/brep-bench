use crate::helpers::*;
use crate::Refusal;
use occt_bnd::brep_bnd_lib::uv_bounds;
use occt_bop::SplitterApi;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::{build_curve3d, orient_closed_solid};
use occt_brepbuilder2::modifier::Transform;
use occt_brepfill::api::MakePipeShell;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::geom2d::{BezierCurve2d, Curve2d, HCurve2d};
use occt_geom::{CylindricalSurface, HSurface, Plane, Shape as Continuity, Surface};
use occt_gp::{gp, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3};
use occt_gprop::face::GFace;
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_shapeanalysis::shape_analysis::FreeBounds;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{Builder, Edge, Face, Shape, ShapeEnum, Shell, State, Wire};
use std::f64::consts::TAU;
use std::sync::Arc;

const ROD_RADIUS: f64 = 500.0;
const ROD_LENGTH: f64 = 2000.0;
const LEAD: f64 = 400.0;
const START: f64 = 0.0;
const STOP: f64 = 720.0;
const SPAN: f64 = 180.0;
const REACH: f64 = 1000.0;
const SAMPLES: usize = 9;
const SQUARE: f64 = 1e-9;

fn plane_face(point: Pnt, normal: Dir, reach: f64) -> Result<Face, Refusal> {
    let surf: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(point, normal)));
    Ok(MakeFace::surface_bounds(&surf, -reach, reach, -reach, reach, 1e-7)?
        .face_result()?
        .clone())
}

fn found_unique(shape: &Shape, kind: ShapeEnum) -> Vec<Shape> {
    let mut seen: Vec<Shape> = Vec::new();
    let mut ex = Explorer::find(shape, kind);
    while ex.more() {
        let cur = ex.current();
        if !seen.iter().any(|s| cur.is_same(s)) {
            seen.push(cur.clone());
        }
        ex.next();
    }
    seen
}

fn make_compound(shapes: &[Shape]) -> Result<Shape, Refusal> {
    let comp = Builder.make_compound();
    for s in shapes {
        Builder.add(comp.as_shape(), s)?;
    }
    Ok(comp.into_shape())
}

fn leads(face: &Face, slope: f64) -> Result<i32, Refusal> {
    let gface = GFace::with_face(face, false)?;
    let (u0, u1, v0, v1) = uv_bounds(face).map_err(|e| Refusal(format!("uv_bounds: {e:?}")))?;
    let mut fc = FaceClassifier::new();
    let mut sign: i32 = 0;
    for i in 0..SAMPLES {
        for j in 0..SAMPLES {
            let u = u0 + (u1 - u0) * (i as f64 + 0.5) / SAMPLES as f64;
            let v = v0 + (v1 - v0) * (j as f64 + 0.5) / SAMPLES as f64;
            let ok = fc
                .perform(face, &Pnt2d::new(u, v), 1e-9, false, 0.1)
                .map(|()| fc.state() == State::In)
                .unwrap_or(false);
            if !ok {
                continue;
            }
            let (p, n) = gface.normal(u, v)?;
            let w = Vec3::new(-p.y(), p.x(), slope);
            let nm = n.magnitude();
            let wm = w.magnitude();
            if nm == 0.0 || wm == 0.0 {
                continue;
            }
            let c = n.dot(&w) / (nm * wm);
            if c.abs() >= SQUARE {
                let s = if c > 0.0 { 1 } else { -1 };
                if sign != 0 && sign != s {
                    return Err("a face is split short of its contact".into());
                }
                sign = s;
            }
        }
    }
    Ok(sign)
}

fn threaded_motion(lead: f64, start: f64, degrees: f64) -> Trsf {
    let mut rot = Trsf::new();
    rot.set_rotation(&gp::OZ, (degrees - start).to_radians());
    let mut rise = Trsf::new();
    rise.set_translation(&Vec3::new(0.0, 0.0, lead * (degrees - start) / 360.0));
    rise.multiplied(&rot)
}

fn thread_path(lead: f64, start: f64, stop: f64) -> Result<Wire, Refusal> {
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        1.0,
    )?));
    let a0 = start.to_radians();
    let a1 = stop.to_radians();
    let h0 = lead * start / 360.0;
    let h1 = lead * stop / 360.0;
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
            return Err("MakePipeShell could not sweep the leading face's rim".into());
        }
        sewing.add(pipe.shape())?;
        ex_w.next();
    }
    sewing.add(face_a)?;
    sewing.add(face_b)?;
    sewing.perform()?;

    let sewed = sewing.sewed_shape();
    let ex_shell = Explorer::find(sewed, ShapeEnum::Shell);
    if !ex_shell.more() {
        return Err("the swept face did not sew into a shell".into());
    }
    let shell_shape = ex_shell.current().clone();
    if !bt::is_closed(&shell_shape) {
        return Err("the swept face shell is not closed".into());
    }
    let shell = Shell::from_shape_unchecked(shell_shape);
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    outward(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let tool = box_corners(
        Pnt::new(250.0, -50.0, 200.0),
        Pnt::new(350.0, 50.0, 300.0),
    )?;
    // The only contact plane crossing the box is y = 0 (for faces x = 250 and x = 350).
    let cut_plane = plane_face(gp::ORIGIN, Dir::DY, REACH)?;
    let mut splitter = SplitterApi::new();
    splitter.set_arguments(found_unique(&tool, ShapeEnum::Shell));
    splitter.set_tools(vec![cut_plane.into_shape()]);
    splitter.build();
    if !splitter.is_done() {
        return Err("Splitter could not split the box along its contact".into());
    }

    let slope = LEAD / TAU;
    let mut leading_faces = Vec::new();
    for fsh in found_unique(splitter.shape(), ShapeEnum::Face) {
        let f = Face::from_shape_unchecked(fsh);
        if leads(&f, slope)? > 0 {
            leading_faces.push(f.into_shape());
        }
    }

    let spans = ((STOP - START) / SPAN - 1e-9).ceil() as usize;
    let mut pieces = vec![tool];
    let comp = make_compound(&leading_faces)?;
    for k in 0..spans {
        let a = START + (STOP - START) * (k as f64) / (spans as f64);
        let b = START + (STOP - START) * ((k + 1) as f64) / (spans as f64);
        let path = thread_path(LEAD, a, b)?;
        let ma = threaded_motion(LEAD, START, a);
        let mb = threaded_motion(LEAD, START, b);
        let at_a = found_unique(Transform::new(&comp, &ma, true)?.shape()?, ShapeEnum::Face);
        let at_b = found_unique(Transform::new(&comp, &mb, true)?.shape()?, ShapeEnum::Face);
        for (fa, fb) in at_a.iter().zip(at_b.iter()) {
            pieces.push(piped(&path, fa, fb)?);
        }
    }

    let mut rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    for piece in &pieces {
        rod = cut(&rod, piece)?;
    }
    Ok(rod)
}
