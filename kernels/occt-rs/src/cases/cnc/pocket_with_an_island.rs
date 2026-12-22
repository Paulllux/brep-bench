use crate::helpers::*;
use crate::Refusal;
use occt_bnd::brep_bnd_lib::{self, uv_bounds};
use occt_bnd::BndBox;
use occt_bop::{Cut, SplitterApi};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_brepbuilder2::reshape::ReShape;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::{HSurface, Plane, Surface};
use occt_gp::{gp, Ax1, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3, D};
use occt_gprop::face::GFace;
use occt_gprop::volume_properties;
use occt_prim::revol::MakeRevol;
use occt_shapeanalysis::shape_analysis::outer_wire;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, State, Vertex, Wire};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const CLEAR: f64 = 5.0;
const WALL: [(f64, f64); 4] = [(25.0, 25.0), (135.0, 25.0), (135.0, 85.0), (25.0, 85.0)];
const WALL_ROUND: f64 = 7.0;
const ISLAND: (f64, f64) = (60.0, 55.0);
const ISLAND_PATH: f64 = 20.0;
const HOLES: [(f64, f64); 4] = [(8.0, 8.0), (152.0, 8.0), (152.0, 102.0), (8.0, 102.0)];
const REACH: f64 = 100.0;
const SAMPLES: usize = 9;
const SQUARE: f64 = 1e-9;
const BATCH: usize = 48;

fn meridian_poly(pts: &[(f64, f64)]) -> Result<Shape, Refusal> {
    let n = pts.len();
    let mut edges = Vec::with_capacity(n);
    for k in 0..n {
        let a = Pnt::new(pts[k].0, 0.0, pts[k].1);
        let b = Pnt::new(pts[(k + 1) % n].0, 0.0, pts[(k + 1) % n].1);
        edges.push(MakeEdge::from_points(&a, &b)?.edge()?.clone());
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

fn flat(radius: f64, length: f64) -> Result<Shape, Refusal> {
    meridian_poly(&[(0.0, 0.0), (radius, 0.0), (radius, length), (0.0, length)])
}

fn drill(radius: f64, half_deg: f64, length: f64) -> Result<Shape, Refusal> {
    let shoulder = radius / half_deg.to_radians().tan();
    meridian_poly(&[(0.0, 0.0), (radius, shoulder), (radius, length), (0.0, length)])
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
            return Err("unexpected aslant move in pocket_with_an_island".into());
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

fn rounded_loop(p: &mut Program, corners: &[(f64, f64)], radius: f64, z: f64) -> Result<(), Refusal> {
    let n = corners.len();
    let unit = |k: usize| -> (f64, f64) {
        let (ax, ay) = corners[k % n];
        let (bx, by) = corners[(k + 1) % n];
        let len = (bx - ax).hypot(by - ay);
        ((bx - ax) / len, (by - ay) / len)
    };
    for k in 1..=n {
        let (vx, vy) = corners[k % n];
        let (ix, iy) = unit(k - 1);
        let (ox, oy) = unit(k);
        let left = ix * oy - iy * ox > 0.0;
        let (sx, sy) = if left { (-iy, ix) } else { (iy, -ix) };
        let a = (vx - radius * ix, vy - radius * iy, z);
        let b = (vx + radius * ox, vy + radius * oy, z);
        p.line(a)?;
        p.arc((a.0 + radius * sx, a.1 + radius * sy), b, left)?;
    }
    let (fx, fy) = corners[0];
    let (gx, gy) = corners[1 % n];
    p.line((0.5 * (fx + gx), 0.5 * (fy + gy), z))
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

fn across_wall(y: f64) -> (f64, f64) {
    let lo = WALL[0].1 + WALL_ROUND;
    let hi = WALL[2].1 - WALL_ROUND;
    let inset = if y < lo {
        lo - y
    } else if y > hi {
        y - hi
    } else {
        0.0
    };
    let x = WALL_ROUND - (WALL_ROUND * WALL_ROUND - inset * inset).sqrt();
    (WALL[0].0 + x, WALL[1].0 - x)
}

fn raster(y: f64) -> Vec<(f64, f64)> {
    let (a, b) = across_wall(y);
    let dy = y - ISLAND.1;
    if dy.abs() >= ISLAND_PATH {
        vec![(a, b)]
    } else {
        let half = (ISLAND_PATH * ISLAND_PATH - dy * dy).sqrt();
        vec![(a, ISLAND.0 - half), (ISLAND.0 + half, b)]
    }
}

fn plunged<F: FnOnce(&mut Program) -> Result<(), Refusal>>(
    p: &mut Program,
    at: (f64, f64),
    depth: f64,
    cut_fn: F,
) -> Result<(), Refusal> {
    p.line((at.0, at.1, CLEAR))?;
    p.line((at.0, at.1, depth))?;
    cut_fn(p)?;
    let end = p.tip();
    p.line((end.0, end.1, CLEAR))
}

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(0.0, 0.0, -20.0), Pnt::new(160.0, 110.0, 0.0))?;
    let mut pocket = Program::new(flat(5.0, 30.0)?, (ISLAND.0, ISLAND.1, CLEAR))?;
    for &z in &[-4.0, -8.0, -12.0] {
        for k in 0..15 {
            let y = 26.0 + 4.0 * k as f64;
            for (a, b) in raster(y) {
                plunged(&mut pocket, (a, y), z, |p| p.line((b, y, z)))?;
            }
        }
        plunged(&mut pocket, (80.0, 25.0), z, |p| {
            rounded_loop(p, &WALL, WALL_ROUND, z)
        })?;
        let point = (ISLAND.0 + ISLAND_PATH, ISLAND.1);
        plunged(&mut pocket, point, z, |p| {
            p.arc(ISLAND, (point.0, point.1, z), false)
        })?;
    }

    let mut bore = Program::new(flat(3.0, 30.0)?, (ISLAND.0, ISLAND.1, CLEAR))?;
    for &z in &[-3.0, -6.0] {
        bore.line((ISLAND.0, ISLAND.1, z))?;
        bore.line((ISLAND.0 + 6.0, ISLAND.1, z))?;
        bore.arc(ISLAND, (ISLAND.0 + 6.0, ISLAND.1, z), true)?;
        bore.line((ISLAND.0, ISLAND.1, z))?;
    }
    bore.line((ISLAND.0, ISLAND.1, CLEAR))?;

    let mut holes = Program::new(drill(4.0, 45.0, 30.0)?, (HOLES[0].0, HOLES[0].1, CLEAR))?;
    for &(x, y) in &HOLES {
        holes.line((x, y, CLEAR))?;
        for &(down, up) in &[(-5.0, 2.0), (-10.0, 2.0), (-14.0, CLEAR)] {
            holes.line((x, y, down))?;
            holes.line((x, y, up))?;
        }
    }

    let mut all = pocket.swept;
    all.extend(bore.swept);
    all.extend(holes.swept);
    cut_all(plate, all)
}
