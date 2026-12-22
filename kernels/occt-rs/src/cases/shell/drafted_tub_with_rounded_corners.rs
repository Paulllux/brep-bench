use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_classify::brep_class::FaceClassifier;
use occt_geom::{Circle, ConicalSurface, Curve, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_sewing::Sewing;
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Builder, Face, Shape, ShapeEnum, Shell, State};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

const A: f64 = 15.0;
const B: f64 = 10.0;
const R0: f64 = 5.0;
const HEIGHT: f64 = 15.0;
const DRAFT_DEG: f64 = 5.0;
const THICKNESS: f64 = 2.0;

fn rounded_rect_face(z: f64, r: f64) -> Result<Face, Refusal> {
    let corners = [(A, B), (-A, B), (-A, -B), (A, -B)];
    let angles = [
        (0.0, FRAC_PI_2),
        (FRAC_PI_2, PI),
        (PI, 3.0 * FRAC_PI_2),
        (3.0 * FRAC_PI_2, TAU),
    ];
    let segs = [
        (Pnt::new(A, B + r, z), Pnt::new(-A, B + r, z)),
        (Pnt::new(-A - r, B, z), Pnt::new(-A - r, -B, z)),
        (Pnt::new(-A, -B - r, z), Pnt::new(A, -B - r, z)),
        (Pnt::new(A + r, -B, z), Pnt::new(A + r, B, z)),
    ];
    let mut edges = Vec::with_capacity(8);
    for k in 0..4 {
        let (cx, cy) = corners[k];
        let ax = Ax2::new(Pnt::new(cx, cy, z), Dir::DZ, Dir::DX)?;
        let c = Arc::new(Curve::Circle(Circle::new(ax, r)?));
        edges.push(MakeEdge::curve_params(&c, angles[k].0, angles[k].1)?.edge()?.clone());
        edges.push(MakeEdge::from_points(&segs[k].0, &segs[k].1)?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z),
        Dir::DZ,
        Dir::DX,
    )?)));
    Ok(MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone())
}

fn drafted_block(z0: f64, z1: f64, r_at_0: f64, alpha: f64) -> Result<Shape, Refusal> {
    let ta = alpha.tan();
    let r0 = r_at_0 + z0 * ta;
    let r1 = r_at_0 + z1 * ta;
    let slant = (z1 - z0) / alpha.cos();

    let mut faces: Vec<Face> = Vec::with_capacity(10);
    faces.push(rounded_rect_face(z0, r0)?);
    faces.push(rounded_rect_face(z1, r1)?);

    // 4 slanted planar walls
    faces.push(polygon_face(&[
        Pnt::new(-A, -B - r0, z0),
        Pnt::new(A, -B - r0, z0),
        Pnt::new(A, -B - r1, z1),
        Pnt::new(-A, -B - r1, z1),
    ])?);
    faces.push(polygon_face(&[
        Pnt::new(A + r0, -B, z0),
        Pnt::new(A + r0, B, z0),
        Pnt::new(A + r1, B, z1),
        Pnt::new(A + r1, -B, z1),
    ])?);
    faces.push(polygon_face(&[
        Pnt::new(A, B + r0, z0),
        Pnt::new(-A, B + r0, z0),
        Pnt::new(-A, B + r1, z1),
        Pnt::new(A, B + r1, z1),
    ])?);
    faces.push(polygon_face(&[
        Pnt::new(-A - r0, B, z0),
        Pnt::new(-A - r0, -B, z0),
        Pnt::new(-A - r1, -B, z1),
        Pnt::new(-A - r1, B, z1),
    ])?);

    // 4 quarter-conical corners
    let corners = [(A, B), (-A, B), (-A, -B), (A, -B)];
    let angles = [
        (0.0, FRAC_PI_2),
        (FRAC_PI_2, PI),
        (PI, 3.0 * FRAC_PI_2),
        (3.0 * FRAC_PI_2, TAU),
    ];
    for k in 0..4 {
        let (cx, cy) = corners[k];
        let ax3 = Ax3::new(Pnt::new(cx, cy, z0), Dir::DZ, Dir::DX)?;
        let cone_s = Arc::new(Surface::Cone(ConicalSurface::new(ax3, alpha, r0)?));
        let f = MakeFace::surface_bounds(&cone_s, angles[k].0, angles[k].1, 0.0, slant, 1e-7)?
            .face_result()?
            .clone();
        faces.push(f);
    }

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for f in &faces {
        sewing.add(f.as_shape())?;
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let ex = Explorer::find(&sewed, ShapeEnum::Shell);
    if !ex.more() {
        return Err("Sewing produced no shell for drafted tub".into());
    }
    let sh = Shell::from_shape_unchecked(ex.current().clone());
    let solid = Builder.make_solid();
    Builder.add(solid.as_shape(), sh.as_shape())?;
    let shape = solid.into_shape();
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return Ok(shape.reversed());
        }
    }
    Ok(shape)
}

fn face_through(solid: &Shape, pt: Pnt) -> Result<Face, Refusal> {
    let mut found = Vec::new();
    for f in all_faces(solid) {
        let (Some(surf), loc) = bt::surface(&f) else {
            continue;
        };
        let pt_local = match loc.transformation().inverted() {
            Ok(inv) => pt.transformed(&inv),
            Err(_) => pt,
        };
        let mut sas = ShapeAnalysisSurface::new(surf);
        let uv = sas.value_of_uv(pt_local, 1e-6);
        if sas.value(uv.x(), uv.y()).distance(&pt_local) < 1e-5 {
            let mut fc = FaceClassifier::new();
            if fc.perform(&f, &uv, 1e-5, false, 0.1).is_ok()
                && matches!(fc.state(), State::In | State::On)
            {
                found.push(f);
            }
        }
    }
    if found.len() == 1 {
        Ok(found.into_iter().next().unwrap())
    } else {
        Err(Refusal(format!(
            "expected 1 face through point, found {}",
            found.len()
        )))
    }
}

pub fn build() -> Result<Shape, Refusal> {
    let alpha = DRAFT_DEG.to_radians();
    let tub = drafted_block(0.0, HEIGHT, R0, alpha)?;
    let top = face_through(&tub, Pnt::new(0.0, 0.0, HEIGHT))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &tub,
        &[top],
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if maker.is_done() && !maker.shape().is_null() {
        return Ok(maker.shape().clone());
    }
    let cavity = drafted_block(
        THICKNESS,
        HEIGHT + 1.0,
        R0 - THICKNESS / alpha.cos(),
        alpha,
    )?;
    cut(&tub, &cavity)
}
