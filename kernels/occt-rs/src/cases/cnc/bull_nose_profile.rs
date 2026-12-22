use crate::helpers::*;
use crate::Refusal;
use occt_bnd::brep_bnd_lib::{self, uv_bounds};
use occt_bnd::BndBox;
use occt_bop::{Cut, SplitterApi};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_brepbuilder2::reshape::ReShape;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax1, Ax2, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3, D};
use occt_gprop::face::GFace;
use occt_gprop::volume_properties;
use occt_prim::revol::MakeRevol;
use occt_shapeanalysis::shape_analysis::outer_wire;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Face, Shape, ShapeEnum, State, Vertex, Wire};
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::sync::Arc;

const CENTRE: (f64, f64) = (60.0, 60.0);
const LOBE: f64 = 12.0;
const START: (f64, f64, f64) = (102.0, 60.0, 5.0);
const REACH: f64 = 100.0;
const SAMPLES: usize = 9;
const SQUARE: f64 = 1e-9;
const BATCH: usize = 48;

fn arc_edge(p1: Pnt, p2: Pnt, p3: Pnt) -> Result<Edge, Refusal> {
    let a = Vec3::from_points(&p1, &p2);
    let b = Vec3::from_points(&p1, &p3);
    let cross = a.crossed(&b);
    let denom = 2.0 * cross.square_magnitude();
    if denom <= 1e-24 {
        return Err("collinear points in arc".into());
    }
    let u = b
        .crossed(&cross)
        .multiplied(a.square_magnitude())
        .added(&cross.crossed(&a).multiplied(b.square_magnitude()))
        .divided(denom);
    let center = p1.translated(&u);
    let r = center.distance(&p1);
    let normal = Dir::from_vec(cross)?;
    let vx = Dir::from_vec(Vec3::from_points(&center, &p1))?;
    let ax2 = Ax2::new(center, normal, vx)?;
    let v3 = Vec3::from_points(&center, &p3);
    let cx = v3.dot(&Vec3::from_dir(ax2.x_direction()));
    let cy = v3.dot(&Vec3::from_dir(ax2.y_direction()));
    let mut ang = cy.atan2(cx);
    if ang <= 0.0 {
        ang += TAU;
    }
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    Ok(MakeEdge::curve_params(&circ, 0.0, ang)?.edge()?.clone())
}

fn meridian_solid(points: &[(f64, f64)], arcs: &[(usize, (f64, f64))]) -> Result<Shape, Refusal> {
    let n = points.len();
    let mut edges = Vec::with_capacity(n);
    for k in 0..n {
        let a = Pnt::new(points[k].0, 0.0, points[k].1);
        let b = Pnt::new(points[(k + 1) % n].0, 0.0, points[(k + 1) % n].1);
        if let Some(&(_, mid)) = arcs.iter().find(|&&(idx, _)| idx == k) {
            let m = Pnt::new(mid.0, 0.0, mid.1);
            edges.push(arc_edge(a, m, b)?);
        } else {
            edges.push(MakeEdge::from_points(&a, &b)?.edge()?.clone());
        }
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let xz: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        gp::ORIGIN,
        D::NY,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&xz, &wire, true)?
        .face_result()?
        .clone();
    Ok(MakeRevol::full(face.as_shape(), &gp::OZ, true)?.shape().clone())
}

fn bull(radius: f64, corner: f64, length: f64) -> Result<Shape, Refusal> {
    let flat_end = radius - corner;
    let middle = (
        flat_end + corner * FRAC_1_SQRT_2,
        corner - corner * FRAC_1_SQRT_2,
    );
    meridian_solid(
        &[
            (0.0, 0.0),
            (flat_end, 0.0),
            (radius, corner),
            (radius, length),
            (0.0, length),
        ],
        &[(1, middle)],
    )
}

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

fn leads_vel<F: Fn(Pnt) -> Vec3>(face: &Face, velocity: F) -> Result<i32, Refusal> {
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
            let w = velocity(p);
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

fn split_shell(tool: &Shape, cuts: Vec<Shape>) -> Result<Vec<Shape>, Refusal> {
    if cuts.is_empty() {
        return Ok(found_unique(tool, ShapeEnum::Face));
    }
    let mut sp = SplitterApi::new();
    sp.set_arguments(found_unique(tool, ShapeEnum::Shell));
    sp.set_tools(cuts);
    sp.build();
    if !sp.is_done() {
        return Err("Splitter could not split the cutter along its contact".into());
    }
    Ok(found_unique(sp.shape(), ShapeEnum::Face))
}

fn flattened(solid: &Shape, axis: Ax1) -> Result<Shape, Refusal> {
    let d = *axis.direction();
    let dv = Vec3::from_dir(&d);
    let origin = *axis.location();
    let mut reshape = ReShape::new();
    let mut changed = false;

    for fsh in found_unique(solid, ShapeEnum::Face) {
        let face = Face::from_shape_unchecked(fsh);
        let (Some(surf), _) = bt::surface(&face) else {
            continue;
        };
        if !matches!(*surf, Surface::Revolution(_)) {
            continue;
        }
        let gface = GFace::with_face(&face, false)?;
        let (u0, u1, v0, v1) = uv_bounds(&face).map_err(|e| Refusal(format!("uv_bounds: {e:?}")))?;
        let (p, n) = gface.normal(0.5 * (u0 + u1), 0.5 * (v0 + v1))?;
        let nm = n.magnitude();
        if nm == 0.0 || n.divided(nm).crossed(&dv).magnitude() > 1e-9 {
            continue;
        }
        let level = Vec3::from_points(&origin, &p).dot(&dv);
        let verts = found_unique(face.as_shape(), ShapeEnum::Vertex);
        let all_flat = verts.iter().all(|vsh| {
            let v = Vertex::from_shape_unchecked(vsh.clone());
            let vp = bt::pnt(&v);
            (Vec3::from_points(&origin, &vp).dot(&dv) - level).abs() <= 1e-9
        });
        if !all_flat {
            continue;
        }
        let normal = if n.dot(&dv) > 0.0 { d } else { d.reversed() };
        let pl: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(p, normal)));
        let outer = outer_wire(&face);
        let mut mf = MakeFace::surface_wire(&pl, &outer, true)?;
        for wsh in found_unique(face.as_shape(), ShapeEnum::Wire) {
            let w = Wire::from_shape_unchecked(wsh);
            if !w.as_shape().is_same(outer.as_shape()) {
                mf.add(&w)?;
            }
        }
        if !mf.is_done() {
            return Err("flat face rebuild failed".into());
        }
        reshape.replace(face.as_shape(), mf.face_result()?.as_shape());
        changed = true;
    }

    if changed {
        Ok(reshape.apply(solid, ShapeEnum::Shape)?)
    } else {
        Ok(solid.clone())
    }
}

fn outward(solid: Shape) -> Result<Shape, Refusal> {
    let vp = volume_properties(&solid, false, false)?;
    if vp.mass() < 0.0 {
        Ok(solid.reversed())
    } else {
        Ok(solid)
    }
}

fn standing(tip: (f64, f64, f64), axis: (f64, f64, f64)) -> Result<Trsf, Refusal> {
    let a = Vec3::new(axis.0, axis.1, axis.2).normalized()?;
    let z = Vec3::new(0.0, 0.0, 1.0);
    let k = z.crossed(&a);
    let mut rot = Trsf::new();
    if k.magnitude() > 1e-15 {
        rot.set_rotation(&Ax1::new(gp::ORIGIN, Dir::from_vec(k)?), z.angle(&a)?);
    } else if a.z() < 0.0 {
        rot.set_rotation(&gp::OX, PI);
    }
    let mut shift = Trsf::new();
    shift.set_translation(&Vec3::new(tip.0, tip.1, tip.2));
    Ok(shift.multiplied(&rot))
}

struct Program {
    cutter: Shape,
    trsf: Trsf,
    swept: Vec<Shape>,
}

impl Program {
    fn new(cutter: Shape, tip: (f64, f64, f64)) -> Result<Self, Refusal> {
        Ok(Self {
            cutter,
            trsf: standing(tip, (0.0, 0.0, 1.0))?,
            swept: Vec::new(),
        })
    }

    fn tip(&self) -> (f64, f64, f64) {
        gp::ORIGIN.transformed(&self.trsf).coord()
    }

    fn axis(&self) -> Vec3 {
        Vec3::from_dir(&Dir::DZ.transformed(&self.trsf))
    }

    fn placed(&self) -> Result<Shape, Refusal> {
        Ok(Transform::new(&self.cutter, &self.trsf, true)?.shape()?.clone())
    }

    fn line(&mut self, to: (f64, f64, f64)) -> Result<(), Refusal> {
        let tip = self.tip();
        let d = Vec3::new(to.0 - tip.0, to.1 - tip.1, to.2 - tip.2);
        let dmag = d.magnitude();
        if dmag <= 1e-12 {
            return Ok(());
        }
        let a = self.axis();
        let along = d.dot(&a);
        let across = d.subtracted(&a.multiplied(along));
        let tool = self.placed()?;

        let cuts = if across.magnitude() <= 1e-12 * dmag {
            vec![]
        } else if along.abs() <= 1e-12 * dmag {
            vec![plane_face(Pnt::new(tip.0, tip.1, tip.2), Dir::from_vec(d)?, REACH)?.into_shape()]
        } else {
            return Err("unexpected aslant move on bull-nose mill".into());
        };

        let faces = split_shell(&tool, cuts)?;
        self.swept.push(tool);
        for fsh in faces {
            let face = Face::from_shape_unchecked(fsh);
            if leads_vel(&face, |_| d)? > 0 {
                self.swept.push(extrude(face.as_shape(), d)?);
            }
        }
        let mut step = Trsf::new();
        step.set_translation(&d);
        self.trsf = step.multiplied(&self.trsf);
        Ok(())
    }

    fn arc(&mut self, centre: (f64, f64), to: (f64, f64, f64), anticlockwise: bool) -> Result<(), Refusal> {
        let tip = self.tip();
        let a0 = (tip.1 - centre.1).atan2(tip.0 - centre.0);
        let a1 = (to.1 - centre.1).atan2(to.0 - centre.0);
        let mut sweep = if anticlockwise { a1 - a0 } else { a0 - a1 };
        sweep = sweep.rem_euclid(TAU);
        if sweep <= 1e-9 {
            sweep = TAU;
        }
        let degrees = sweep.to_degrees() * if anticlockwise { 1.0 } else { -1.0 };
        self.turn((centre.0, centre.1, 0.0), (0.0, 0.0, 1.0), degrees)
    }

    fn turn(&mut self, origin: (f64, f64, f64), axis: (f64, f64, f64), degrees: f64) -> Result<(), Refusal> {
        let tip = self.tip();
        let k = Vec3::new(axis.0, axis.1, axis.2).normalized()?;
        let r = Vec3::new(tip.0 - origin.0, tip.1 - origin.1, tip.2 - origin.2);
        let mut velocity = k.crossed(&r);
        if velocity.magnitude() <= 1e-12 {
            velocity = k.crossed(&self.axis());
        }
        let cuts = vec![
            plane_face(Pnt::new(tip.0, tip.1, tip.2), Dir::from_vec(velocity)?, REACH)?.into_shape(),
        ];
        let line = Ax1::new(Pnt::new(origin.0, origin.1, origin.2), Dir::from_vec(k)?);
        let eff_axis = if degrees >= 0.0 { line } else { line.reversed() };
        let eff_deg = degrees.abs();
        let eff_orig = *eff_axis.location();
        let eff_dir = Vec3::from_dir(eff_axis.direction());

        let tool = self.placed()?;
        let split_faces = split_shell(&tool, cuts)?;
        let mut leading = Vec::new();
        for fsh in split_faces {
            let face = Face::from_shape_unchecked(fsh);
            if leads_vel(&face, |p| eff_dir.crossed(&Vec3::from_points(&eff_orig, &p)))? > 0 {
                leading.push(face.into_shape());
            }
        }
        let spans = (eff_deg / 180.0 - 1e-9).ceil().max(1.0) as usize;
        let step_deg = eff_deg / spans as f64;
        self.swept.push(tool);
        for k_idx in 0..spans {
            for f in &leading {
                let start_f = if k_idx == 0 {
                    f.clone()
                } else {
                    rotate(f, eff_axis, (k_idx as f64 * step_deg).to_radians())?
                };
                let rev = revolve(&start_f, eff_axis, step_deg.to_radians())?;
                self.swept.push(outward(flattened(&rev, eff_axis)?)?);
            }
        }
        let mut step = Trsf::new();
        step.set_rotation(&line, degrees.to_radians());
        self.trsf = step.multiplied(&self.trsf);
        Ok(())
    }
}

fn cut_all(mut block: Shape, pieces: Vec<Shape>) -> Result<Shape, Refusal> {
    let mut b_block = BndBox::new();
    let _ = brep_bnd_lib::add(&block, &mut b_block, false);
    let mut kept = Vec::new();
    for p in pieces {
        let mut bp = BndBox::new();
        if brep_bnd_lib::add(&p, &mut bp, false).is_ok() && !bp.is_out(&b_block) {
            kept.push(p);
        }
    }
    for chunk in kept.chunks(BATCH) {
        let op = Cut::new_multi(vec![block], chunk.to_vec());
        if !op.is_done() {
            return Err("Cut declined what the cutters sweep".into());
        }
        block = op.shape().clone();
    }
    Ok(block)
}

fn about(r: f64, degrees: f64) -> (f64, f64) {
    let a = degrees.to_radians();
    (CENTRE.0 + r * a.cos(), CENTRE.1 + r * a.sin())
}

fn toward(a: (f64, f64), b: (f64, f64), r: f64, z: f64) -> (f64, f64, f64) {
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    (
        a.0 + r * (b.0 - a.0) / len,
        a.1 + r * (b.1 - a.1) / len,
        z,
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let valley = (2500.0 - 1200.0 * 3.0_f64.sqrt()).sqrt() - LOBE;
    let plate = box_corners(Pnt::new(0.0, 0.0, -16.0), Pnt::new(120.0, 120.0, 0.0))?;
    let mut p = Program::new(bull(4.0, 1.5, 25.0)?, START)?;
    for &z in &[-4.0, -8.0, -10.0] {
        p.line((START.0, START.1, z))?;
        for k in 0..6 {
            let lobe = about(30.0, 60.0 * k as f64);
            let dip = about(40.0, 60.0 * k as f64 + 30.0);
            let after = about(30.0, 60.0 * k as f64 + 60.0);
            p.arc(lobe, toward(lobe, dip, LOBE, z), true)?;
            p.arc(dip, toward(dip, after, valley, z), false)?;
        }
        p.arc(about(30.0, 0.0), (START.0, START.1, z), true)?;
    }
    p.line(START)?;
    cut_all(plate, p.swept)
}
