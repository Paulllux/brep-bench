use crate::helpers::*;
use crate::Refusal;
use occt_bnd::brep_bnd_lib::{self, uv_bounds};
use occt_bnd::BndBox;
use occt_bop::{Cut, SplitterApi};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax1, Ax2, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3, D};
use occt_gprop::face::GFace;
use occt_prim::revol::MakeRevol;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Face, Shape, ShapeEnum, State};
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::sync::Arc;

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

fn ball(radius: f64, length: f64) -> Result<Shape, Refusal> {
    let middle = (radius * FRAC_1_SQRT_2, radius - radius * FRAC_1_SQRT_2);
    meridian_solid(
        &[(0.0, 0.0), (radius, radius), (radius, length), (0.0, length)],
        &[(0, middle)],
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

fn leads_const(face: &Face, slide: Vec3) -> Result<i32, Refusal> {
    let gface = GFace::with_face(face, false)?;
    let (u0, u1, v0, v1) = uv_bounds(face).map_err(|e| Refusal(format!("uv_bounds: {e:?}")))?;
    let wm = slide.magnitude();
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
            let (_, n) = gface.normal(u, v)?;
            let nm = n.magnitude();
            if nm == 0.0 || wm == 0.0 {
                continue;
            }
            let c = n.dot(&slide) / (nm * wm);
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

fn split_shape(args: Vec<Shape>, tools: Vec<Shape>) -> Result<Vec<Shape>, Refusal> {
    let mut sp = SplitterApi::new();
    sp.set_arguments(args);
    sp.set_tools(tools);
    sp.build();
    if !sp.is_done() {
        return Err("Splitter could not split the tool along its contact".into());
    }
    Ok(found_unique(sp.shape(), ShapeEnum::Face))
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

        let faces = if across.magnitude() <= 1e-12 * dmag {
            found_unique(&tool, ShapeEnum::Face)
        } else if along.abs() <= 1e-12 * dmag {
            let cut_p = plane_face(Pnt::new(tip.0, tip.1, tip.2), Dir::from_vec(d)?, REACH)?;
            split_shape(found_unique(&tool, ShapeEnum::Shell), vec![cut_p.into_shape()])?
        } else {
            let mut out = Vec::new();
            for fsh in found_unique(&tool, ShapeEnum::Face) {
                let face = Face::from_shape_unchecked(fsh.clone());
                let (Some(surf), loc) = bt::surface(&face) else {
                    out.push(fsh);
                    continue;
                };
                match surf.as_ref() {
                    Surface::Sphere(sph) => {
                        let c = sph.location().transformed(loc.transformation());
                        let cut_p = plane_face(c, Dir::from_vec(d)?, REACH)?;
                        out.extend(split_shape(vec![fsh], vec![cut_p.into_shape()])?);
                    }
                    Surface::Cylinder(_) => {
                        let cut_p = plane_face(
                            Pnt::new(tip.0, tip.1, tip.2),
                            Dir::from_vec(across)?,
                            REACH,
                        )?;
                        out.extend(split_shape(vec![fsh], vec![cut_p.into_shape()])?);
                    }
                    Surface::Plane(_) => {
                        out.push(fsh);
                    }
                    _ => {
                        return Err(
                            "a cutter slid aslant its axis touches what it sweeps along no plane on a torus or cone"
                                .into(),
                        );
                    }
                }
            }
            out
        };

        self.swept.push(tool);
        for fsh in faces {
            let face = Face::from_shape_unchecked(fsh);
            if leads_const(&face, d)? > 0 {
                self.swept.push(extrude(face.as_shape(), d)?);
            }
        }

        let mut step = Trsf::new();
        step.set_translation(&d);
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

fn surface_z(x: f64, y: f64) -> f64 {
    -5.0 + 4.0 * (PI * x / 50.0).sin() * (PI * y / 40.0).sin()
}

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(0.0, 0.0, -20.0), Pnt::new(100.0, 80.0, 0.0))?;
    let mut p = Program::new(ball(3.0, 30.0)?, (-5.0, 0.0, 5.0))?;
    for j in 0..41 {
        let y = 2.0 * j as f64;
        if j % 2 == 0 {
            for i in 0..23 {
                let x = -5.0 + 5.0 * i as f64;
                p.line((x, y, surface_z(x, y)))?;
            }
        } else {
            for i in (0..23).rev() {
                let x = -5.0 + 5.0 * i as f64;
                p.line((x, y, surface_z(x, y)))?;
            }
        }
    }
    p.line((-5.0, 80.0, 5.0))?;
    cut_all(plate, p.swept)
}
