//! Common idiomatic OCCT-Rust builders for brep-bench cases.

use crate::Refusal;
use occt_bop::{Common, Cut, Fuse};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_fillet::{MakeChamfer, MakeFillet};
use occt_geom::{Circle, Curve, GeomCurve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Trsf, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, MakeThickSolid, OffsetMode};
use occt_prim::api::{MakeBox, MakeOneAxis};
use occt_prim::prism::MakePrism;
use occt_prim::revol::MakeRevol;
use occt_shapeupgrade::UnifySameDomain;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp;
use occt_topo::{Edge, Face, IndexedMapOfShape, Shape, ShapeEnum, Wire};
use std::sync::Arc;

pub fn box_from_origin(dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    Ok(MakeBox::new(dx, dy, dz).solid()?.into_shape())
}

pub fn box_corners(p1: Pnt, p2: Pnt) -> Result<Shape, Refusal> {
    Ok(MakeBox::from_corners(&p1, &p2).solid()?.into_shape())
}

pub fn box_at(p: Pnt, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    Ok(MakeBox::from_pnt(&p, dx, dy, dz).solid()?.into_shape())
}

pub fn box_axes(ax: Ax2, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    Ok(MakeBox::from_axes(ax, dx, dy, dz).solid()?.into_shape())
}

pub fn cylinder(ax: Ax2, r: f64, h: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cylinder_axes(ax, r, h).solid()?.into_shape())
}

pub fn cylinder_z(r: f64, h: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cylinder(r, h).solid()?.into_shape())
}

pub fn sphere(center: Pnt, r: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::sphere_center(center, r).solid()?.into_shape())
}

pub fn cone(ax: Ax2, r1: f64, r2: f64, h: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cone_axes(ax, r1, r2, h)?.solid()?.into_shape())
}

pub fn torus(ax: Ax2, r1: f64, r2: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::torus_axes(ax, r1, r2).solid()?.into_shape())
}

pub fn fuse(a: &Shape, b: &Shape) -> Result<Shape, Refusal> {
    let mut op = Fuse::new(a.clone(), b.clone());
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Fuse not done".into()));
    }
    Ok(op.shape().clone())
}

pub fn cut(a: &Shape, b: &Shape) -> Result<Shape, Refusal> {
    let mut op = Cut::new(a.clone(), b.clone());
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Cut not done".into()));
    }
    Ok(op.shape().clone())
}

pub fn common(a: &Shape, b: &Shape) -> Result<Shape, Refusal> {
    let mut op = Common::new(a.clone(), b.clone());
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Common not done".into()));
    }
    Ok(op.shape().clone())
}

pub fn translate(s: &Shape, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    let mut t = Trsf::new();
    t.set_translation(&Vec3::new(dx, dy, dz));
    let tr = Transform::new(s, &t, true)?;
    Ok(tr.shape()?.clone())
}

pub fn rotate(s: &Shape, axis: Ax1, angle_rad: f64) -> Result<Shape, Refusal> {
    let mut t = Trsf::new();
    t.set_rotation(&axis, angle_rad);
    let tr = Transform::new(s, &t, true)?;
    Ok(tr.shape()?.clone())
}

pub fn extrude(profile: &Shape, v: Vec3) -> Result<Shape, Refusal> {
    let p = MakePrism::new(profile, &v, false, true)?;
    Ok(p.shape.clone())
}

pub fn revolve(profile: &Shape, axis: Ax1, angle_rad: f64) -> Result<Shape, Refusal> {
    let r = MakeRevol::new(profile, &axis, angle_rad, true)?;
    Ok(r.shape().clone())
}

pub fn polygon_wire(pts: &[Pnt]) -> Result<Wire, Refusal> {
    let mut edges = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        let me = MakeEdge::from_points(&a, &b)?;
        edges.push(me.edge()?.clone());
    }
    let mw = MakeWire::from_edges(&edges)?;
    Ok(mw.wire()?.clone())
}

pub fn polygon_face(pts: &[Pnt]) -> Result<Face, Refusal> {
    if pts.len() < 3 {
        return Err("polygon needs >= 3 points".into());
    }
    // Newell normal for robust planar frame
    let mut nx = 0.0;
    let mut ny = 0.0;
    let mut nz = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        nx += (a.y() - b.y()) * (a.z() + b.z());
        ny += (a.z() - b.z()) * (a.x() + b.x());
        nz += (a.x() - b.x()) * (a.y() + b.y());
    }
    let dir = Dir::new(nx, ny, nz)?;
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(pts[0], dir)));
    let w = polygon_wire(pts)?;
    let mf = MakeFace::surface_wire(&pl, &w, true)?;
    Ok(mf.face_result()?.clone())
}

pub fn circle_wire(ax: Ax2, r: f64) -> Result<Wire, Refusal> {
    let c = Arc::new(Curve::Circle(Circle::new(ax, r)?));
    let me = MakeEdge::curve(&c)?;
    let mw = MakeWire::from_edges(&[me.edge()?.clone()])?;
    Ok(mw.wire()?.clone())
}

pub fn circle_face(ax: Ax2, r: f64) -> Result<Face, Refusal> {
    let w = circle_wire(ax, r)?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax))));
    let mf = MakeFace::surface_wire(&pl, &w, true)?;
    Ok(mf.face_result()?.clone())
}

pub fn all_edges(shape: &Shape) -> Vec<Edge> {
    let mut m = IndexedMapOfShape::new();
    top_exp::map_shapes(shape, ShapeEnum::Edge, &mut m);
    (1..=m.extent())
        .map(|i| Edge::from_shape_unchecked(m.find_key(i).clone()))
        .collect()
}

pub fn all_faces(shape: &Shape) -> Vec<Face> {
    let mut m = IndexedMapOfShape::new();
    top_exp::map_shapes(shape, ShapeEnum::Face, &mut m);
    (1..=m.extent())
        .map(|i| Face::from_shape_unchecked(m.find_key(i).clone()))
        .collect()
}

pub fn edge_midpoint(edge: &Edge) -> Option<Pnt> {
    let (Some(c), loc, f, l) = bt::curve(edge) else {
        return None;
    };
    let mut p = c.value(0.5 * (f + l)).ok()?;
    let tr = loc.transformation();
    p.transform(&tr);
    Some(p)
}

pub fn face_point(face: &Face) -> Option<Pnt> {
    let sp = occt_gprop::surface_properties(face.as_shape(), false).ok()?;
    Some(sp.centre_of_mass())
}

pub fn fillet_edges(shape: &Shape, edges: &[Edge], r: f64) -> Result<Shape, Refusal> {
    let mut f = MakeFillet::new(shape.clone());
    for e in edges {
        f.add_radius(r, e);
    }
    f.build();
    if !f.is_done() {
        return Err(Refusal("MakeFillet not done".into()));
    }
    Ok(f.shape()?.clone())
}

pub fn chamfer_edges(shape: &Shape, edges: &[Edge], d: f64) -> Result<Shape, Refusal> {
    let mut c = MakeChamfer::new(shape.clone());
    for e in edges {
        c.add_sym(d, e);
    }
    c.build();
    if !c.is_done() {
        return Err(Refusal("MakeChamfer not done".into()));
    }
    Ok(c.shape()?.clone())
}

pub fn thick_solid(
    shape: &Shape,
    closing_faces: &[Face],
    offset: f64,
    join: JoinType,
) -> Result<Shape, Refusal> {
    let mut ts = MakeThickSolid::new();
    ts.make_thick_solid_by_join(
        shape,
        closing_faces,
        offset,
        1e-5,
        OffsetMode::Skin,
        false,
        false,
        join,
        false,
    );
    if !ts.is_done() {
        return Err(Refusal("MakeThickSolid not done".into()));
    }
    Ok(ts.shape().clone())
}

pub fn offset_solid(shape: &Shape, offset: f64, join: JoinType) -> Result<Shape, Refusal> {
    let mut os = MakeOffsetShape::new();
    os.perform_by_join(
        shape,
        offset,
        1e-5,
        OffsetMode::Skin,
        false,
        false,
        join,
        false,
    );
    if !os.is_done() {
        return Err(Refusal("MakeOffsetShape not done".into()));
    }
    Ok(os.shape().clone())
}

pub fn unify(shape: &Shape) -> Result<Shape, Refusal> {
    let mut u = UnifySameDomain::from_shape(shape.clone(), true, true, false);
    u.build();
    Ok(u.shape().clone())
}

/// `solid` drilled along z, from `z0` to `z1`, by a hole of radius `r` about the line through (x, y).
pub fn drilled(solid: &Shape, x: f64, y: f64, r: f64, z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let axes = Ax2::from_pnt_dir(Pnt::new(x, y, z0), Dir::DZ);
    cut(solid, &cylinder(axes, r, z1 - z0)?)
}

/// The one face of `solid` through `pt`.
pub fn face_through(solid: &Shape, pt: Pnt) -> Result<Face, Refusal> {
    let mut found = Vec::new();
    for f in all_faces(solid) {
        let (Some(surf), loc) = bt::surface(&f) else {
            continue;
        };
        let pt_local = match loc.transformation().inverted() {
            Ok(inv) => pt.transformed(&inv),
            Err(_) => pt,
        };
        let mut sas = occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface::new(surf);
        let uv = sas.value_of_uv(pt_local, 1e-6);
        if sas.value(uv.x(), uv.y()).distance(&pt_local) < 1e-5 {
            let mut fc = occt_classify::brep_class::FaceClassifier::new();
            if fc.perform(&f, &uv, 1e-5, false, 0.1).is_ok()
                && matches!(fc.state(), occt_topo::State::In | occt_topo::State::On)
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
