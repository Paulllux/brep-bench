//! NIST CTC-02: cast housing with 2° drafted hollow shell (all edges filleted R25), two pairs of
//! 3° drafted bolted lugs with 5° rising floors and 10° splayed sides, elliptical 3° drafted side
//! pads, circular 3° drafted end pads, 3° drafted bottom foot with filleted recess, slot, groove,
//! stepped bores, spot-faced lug holes, and 74 drilled holes with 118° points.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepbuilder2::modifier::Transform;
use occt_geom::{
    BSplineSurface, Circle, ConicalSurface, Curve, GeomSurface, HCurve, HSurface, Plane, Surface,
};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Trsf, Vec3};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, TAU};
use std::sync::Arc;

const DRAFT: f64 = 2.0;
const WALL: f64 = 40.0;
const BOTTOM: f64 = -330.0;
const ROUND: f64 = 25.0;
const ABOVE: f64 = 120.0;

const OUTLINE: [[f64; 2]; 8] = [
    [-250.0, 0.0],
    [250.0, 0.0],
    [250.0, 400.0],
    [175.0, 530.0],
    [175.0, 780.0],
    [-175.0, 780.0],
    [-175.0, 530.0],
    [-250.0, 400.0],
];

const FEATURE_DRAFT: f64 = 3.0;
const LUG_TOP: f64 = 40.0;
const LUG_FLOOR: f64 = -40.0;
const FLOOR_RISE: f64 = 5.0;
const SIDE_SPLAY: f64 = 10.0;
const LUG_ROUND: f64 = 10.0;
const STEP_ROUND: f64 = 6.0;

const FOOT: [[f64; 2]; 6] = [
    [-135.0, 115.0],
    [135.0, 115.0],
    [135.0, 365.0],
    [82.5, 465.0],
    [-82.5, 465.0],
    [-135.0, 365.0],
];

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn dir(d: [f64; 3]) -> Result<Dir, Refusal> {
    Ok(Dir::new(d[0], d[1], d[2])?)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mirror_x(s: &Shape) -> Result<Shape, Refusal> {
    let t = Trsf::mirror_ax2(&Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), Dir::DX));
    let tr = Transform::new(s, &t, true)?;
    Ok(tr.shape()?.clone())
}

fn keep_half(shape: &Shape, on: [f64; 3], keep_normal: [f64; 3]) -> Result<Shape, Refusal> {
    let n = dir(keep_normal)?;
    let axes = Ax2::from_pnt_dir(pnt(on), n);
    let vx = axes.x_direction();
    let vy = axes.y_direction();
    let half_w = 1500.0;
    let depth = 3000.0;
    let corner = Pnt::new(
        on[0] - half_w * (vx.x() + vy.x()),
        on[1] - half_w * (vx.y() + vy.y()),
        on[2] - half_w * (vx.z() + vy.z()),
    );
    let h = box_axes(Ax2::new(corner, n, *vx)?, 2.0 * half_w, 2.0 * half_w, depth)?;
    common(shape, &h)
}

fn inset(corners: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = corners.len();
    let side = |k: usize| {
        let (a, b) = (corners[k], corners[(k + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        ([a[0] - t[1] * d, a[1] + t[0] * d], t)
    };
    (0..n)
        .map(|k| {
            let ((p, u), (q, v)) = (side((k + n - 1) % n), side(k));
            let s = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / (u[0] * v[1] - u[1] * v[0]);
            [p[0] + s * u[0], p[1] + s * u[1]]
        })
        .collect()
}

/// Exact drafted polygon solid: `pts_ccw` lies at `z = z_ref`, walls lean inward by `draft_deg`
/// as `z` decreases (so wider at `z_hi`, narrower at `z_lo`). Every face is an exact `Plane`.
fn drafted_polygon(
    pts_ccw: &[[f64; 2]],
    z_ref: f64,
    z_lo: f64,
    z_hi: f64,
    draft_deg: f64,
) -> Result<Shape, Refusal> {
    let t = draft_deg.to_radians().tan();
    let lo = inset(pts_ccw, (z_ref - z_lo) * t);
    let hi = inset(pts_ccw, (z_ref - z_hi) * t);
    let n = pts_ccw.len();

    let mut sewing = Sewing::new(1e-5, true, true, true, false);
    let lo_pts: Vec<Pnt> = lo.iter().map(|&[x, y]| Pnt::new(x, y, z_lo)).collect();
    let hi_pts: Vec<Pnt> = hi.iter().map(|&[x, y]| Pnt::new(x, y, z_hi)).collect();
    let mut lo_rev = lo_pts.clone();
    lo_rev.reverse();
    sewing.add(polygon_face(&lo_rev)?.as_shape())?;
    sewing.add(polygon_face(&hi_pts)?.as_shape())?;

    for k in 0..n {
        let kn = (k + 1) % n;
        let side = polygon_face(&[lo_pts[k], lo_pts[kn], hi_pts[kn], hi_pts[k]])?;
        sewing.add(side.as_shape())?;
    }
    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal("drafted_polygon: sewing produced no shell".into()));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn rounded_body(pts_ccw: &[[f64; 2]], floor: f64) -> Result<Shape, Refusal> {
    let piece = drafted_polygon(pts_ccw, 0.0, floor, ABOVE, DRAFT)?;
    let edges = all_edges(&piece);
    fillet_edges(&piece, &edges, ROUND)
}

fn hollow() -> Result<Shape, Refusal> {
    let body = rounded_body(&OUTLINE, BOTTOM)?;
    let body = keep_half(&body, [0.0, 0.0, 0.0], [0.0, 0.0, -1.0])?;
    let inset_d = WALL / DRAFT.to_radians().cos();
    let cavity = rounded_body(&inset(&OUTLINE, inset_d), BOTTOM + WALL)?;
    cut(&body, &cavity)
}

struct Lug {
    outline: Vec<[f64; 2]>,
    rim: f64,
    step: f64,
    wall: f64,
    y_min: f64,
    y_max: f64,
    holes: Vec<[f64; 2]>,
}

fn splay() -> f64 {
    SIDE_SPLAY.to_radians().tan()
}

fn wall_at(wall: f64, z: f64) -> f64 {
    wall + z * DRAFT.to_radians().tan()
}

fn lugs() -> Vec<Lug> {
    let w = |x0: f64, y0: f64, x: f64, up: bool| {
        [
            x,
            if up {
                y0 + (x0 - x) * splay()
            } else {
                y0 - (x0 - x) * splay()
            },
        ]
    };
    let wide = Lug {
        outline: vec![
            w(340.0, 50.0, 225.0, false),
            [340.0, 50.0],
            [340.0, 140.0],
            w(340.0, 140.0, 305.0, true),
            w(340.0, 260.0, 305.0, false),
            [340.0, 260.0],
            [340.0, 350.0],
            w(340.0, 350.0, 225.0, true),
        ],
        rim: 340.0,
        step: 270.0,
        wall: 250.0,
        y_min: 50.0,
        y_max: 350.0,
        holes: vec![[302.0, 97.0], [302.0, 302.0]],
    };
    let narrow = Lug {
        outline: vec![
            w(265.0, 574.0, 150.0, false),
            [265.0, 574.0],
            [265.0, 690.0],
            w(265.0, 690.0, 150.0, true),
        ],
        rim: 265.0,
        step: 195.0,
        wall: 175.0,
        y_min: 574.0,
        y_max: 690.0,
        holes: vec![[227.0, 635.0]],
    };
    vec![wide, narrow]
}

fn lug_solid(lug: &Lug) -> Result<Shape, Refusal> {
    let piece = drafted_polygon(
        &lug.outline,
        LUG_TOP,
        LUG_TOP - 100.0,
        LUG_TOP + 40.0,
        FEATURE_DRAFT,
    )?;
    let (s, c) = FLOOR_RISE.to_radians().sin_cos();
    let piece = keep_half(&piece, [lug.rim, 0.0, LUG_FLOOR], [-s, 0.0, c])?;
    let edges = all_edges(&piece);
    let piece = fillet_edges(&piece, &edges, LUG_ROUND)?;
    let piece = keep_half(&piece, [0.0, 0.0, LUG_TOP], [0.0, 0.0, -1.0])?;
    let back = box_corners(
        Pnt::new(0.0, lug.y_min - 50.0, 0.0),
        Pnt::new(lug.step, lug.y_max + 50.0, LUG_TOP + 5.0),
    )?;
    cut(&piece, &back)
}

fn lugged(mut body: Shape, lug: &Lug) -> Result<Shape, Refusal> {
    let l = lug_solid(lug)?;
    let lm = mirror_x(&l)?;
    body = fuse(&body, &l)?;
    body = fuse(&body, &lm)?;

    // Fillet lug-to-wall concave intersection chain (R10)
    let wall_edges: Vec<Edge> = all_edges(&body)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| {
                m.z() < -0.5
                    && m.z() > -95.0
                    && m.y() >= lug.y_min - 35.0
                    && m.y() <= lug.y_max + 35.0
                    && (m.x().abs() - wall_at(lug.wall, m.z())).abs() < 1.5
            })
        })
        .collect();
    if !wall_edges.is_empty() {
        if let Ok(filleted) = fillet_edges(&body, &wall_edges, LUG_ROUND) {
            body = filleted;
        }
    }

    // Fillet step-back edge at x = ±lug.step, z = 0 (R6)
    let step_edges: Vec<Edge> = all_edges(&body)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| {
                m.z().abs() < 1.0
                    && (m.x().abs() - lug.step).abs() < 1.0
                    && m.y() >= lug.y_min - 25.0
                    && m.y() <= lug.y_max + 25.0
            })
        })
        .collect();
    if !step_edges.is_empty() {
        if let Ok(filleted) = fillet_edges(&body, &step_edges, STEP_ROUND) {
            body = filleted;
        }
    }
    Ok(body)
}

/// Elliptical side pad on +X: 240 × 180 ellipse at x = 265, drafted 3° over 35 mm to x = 230.
fn side_pad() -> Result<Shape, Refusal> {
    let (x0, depth) = (265.0, 35.0);
    let grow = depth * FEATURE_DRAFT.to_radians().tan();
    let (yc, zc) = (200.0, -185.0);
    let w = FRAC_1_SQRT_2;
    let semi = |d: [f64; 3], g: f64| if d[1] != 0.0 { 120.0 + g } else { 90.0 + g };
    let halves = [
        [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
        [[0.0, 0.0, -1.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],
    ];

    let mut surfs = Vec::with_capacity(2);
    for dirs in &halves {
        let at = |x: f64, g: f64| -> Vec<Pnt> {
            let p: Vec<[f64; 3]> = dirs.iter().map(|&d| scale(d, semi(d, g))).collect();
            let q = |v: [f64; 3]| Pnt::new(x, yc + v[1], zc + v[2]);
            vec![
                q(p[0]),
                q(add(p[0], p[1])),
                q(p[1]),
                q(add(p[1], p[2])),
                q(p[2]),
            ]
        };
        let near = at(x0, 0.0);
        let far = at(x0 - depth, grow);
        let mut poles = Vec::with_capacity(10);
        let mut weights = Vec::with_capacity(10);
        for i in 0..5 {
            poles.push(near[i]);
            poles.push(far[i]);
            let wi = if i % 2 == 1 { w } else { 1.0 };
            weights.push(wi);
            weights.push(wi);
        }
        let surf = BSplineSurface::new_rational(
            &poles,
            &weights,
            2,
            &[0.0, 0.5, 1.0],
            &[0.0, 1.0],
            &[3, 2, 3],
            &[2, 2],
            2,
            1,
            false,
            false,
        )?;
        surfs.push(surf);
    }

    let mut sewing = Sewing::new(1e-5, true, true, true, false);
    for s in &surfs {
        let hs: HSurface = Arc::new(Surface::BSpline(s.clone()));
        sewing.add(MakeFace::surface(&hs, 1e-7)?.face_result()?.as_shape())?;
    }
    for &(v, x) in &[(0.0, x0), (1.0, x0 - depth)] {
        let e0 = MakeEdge::curve(&Arc::new(surfs[0].v_iso(v)?))?.edge()?.clone();
        let e1 = MakeEdge::curve(&Arc::new(surfs[1].v_iso(v)?))?.edge()?.clone();
        let wire = MakeWire::from_edges(&[e0, e1])?.wire()?.clone();
        let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
            Pnt::new(x, yc, zc),
            Dir::DX,
            Dir::DY,
        )?)));
        let cap = MakeFace::surface_wire(&pl, &wire, true)?
            .face_result()?
            .clone();
        sewing.add(cap.as_shape())?;
    }
    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal("side_pad: sewing produced no shell".into()));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn side_padded(mut body: Shape) -> Result<Shape, Refusal> {
    let pad = side_pad()?;
    let pad_m = mirror_x(&pad)?;
    body = fuse(&body, &pad)?;
    body = fuse(&body, &pad_m)?;
    let edges: Vec<Edge> = all_edges(&body)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| {
                m.z() < -80.0
                    && m.z() > -295.0
                    && m.y() > 60.0
                    && m.y() < 340.0
                    && (m.x().abs() - wall_at(250.0, m.z())).abs() < 1.5
            })
        })
        .collect();
    if !edges.is_empty() {
        if let Ok(filleted) = fillet_edges(&body, &edges, LUG_ROUND) {
            body = filleted;
        }
    }
    Ok(body)
}

fn turned(o: [f64; 3], a: [f64; 3], meridian: &[[f64; 2]]) -> Result<Shape, Refusal> {
    let e = if a[2].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let pts: Vec<Pnt> = meridian
        .iter()
        .map(|m| pnt(add(add(o, scale(a, m[0])), scale(e, m[1]))))
        .collect();
    let face = polygon_face(&pts)?;
    revolve(face.as_shape(), Ax1::new(pnt(o), dir(a)?), TAU)
}

fn drilled_hole(o: [f64; 3], a: [f64; 3], r: f64, depth: f64) -> Result<Shape, Refusal> {
    let tip = depth + r / 59.0_f64.to_radians().tan();
    turned(o, a, &[[-5.0, 0.0], [-5.0, r], [depth, r], [tip, 0.0]])
}

fn end_padded(mut body: Shape) -> Result<Shape, Refusal> {
    let grow = 100.0 + 60.0 * FEATURE_DRAFT.to_radians().tan();
    let t2 = DRAFT.to_radians().tan();
    for &(face_y, a, is_front) in &[(-40.0, 1.0, true), (820.0, -1.0, false)] {
        let pad = turned(
            [0.0, face_y, -140.0],
            [0.0, a, 0.0],
            &[[0.0, 0.0], [0.0, 100.0], [60.0, grow], [60.0, 0.0]],
        )?;
        body = fuse(&body, &pad)?;
        let edges: Vec<Edge> = all_edges(&body)
            .into_iter()
            .filter(|e| {
                edge_midpoint(e).is_some_and(|m| {
                    let y_wall = if is_front {
                        -m.z() * t2
                    } else {
                        780.0 + m.z() * t2
                    };
                    m.z() < -30.0
                        && m.z() > -260.0
                        && m.x().abs() < 120.0
                        && (m.y() - y_wall).abs() < 1.5
                })
            })
            .collect();
        if !edges.is_empty() {
            if let Ok(filleted) = fillet_edges(&body, &edges, LUG_ROUND) {
                body = filleted;
            }
        }
    }
    Ok(body)
}

fn footed(mut body: Shape) -> Result<Shape, Refusal> {
    let foot = drafted_polygon(&FOOT, -360.0, -360.0, -320.0, FEATURE_DRAFT)?;
    body = fuse(&body, &foot)?;
    let edges: Vec<Edge> = all_edges(&body)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| {
                (m.z() + 330.0).abs() < 1.0
                    && m.x().abs() < 150.0
                    && m.y() > 100.0
                    && m.y() < 480.0
            })
        })
        .collect();
    if !edges.is_empty() {
        if let Ok(filleted) = fillet_edges(&body, &edges, LUG_ROUND) {
            body = filleted;
        }
    }
    Ok(body)
}

/// Exact drafted convex rounded-polygon solid (planar sides + conical corner bands + planar caps).
fn drafted_rounded_convex(
    centres: &[[f64; 2]],
    r0: f64,
    z0: f64,
    z1: f64,
    draft_rad: f64,
) -> Result<Shape, Refusal> {
    let n = centres.len();
    let dz = z1 - z0;
    let r1 = r0 - dz * draft_rad.tan();
    let v_len = dz / draft_rad.cos();

    let normals: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let (c0, c1) = (centres[k], centres[(k + 1) % n]);
            let dx = c1[0] - c0[0];
            let dy = c1[1] - c0[1];
            let l = dx.hypot(dy);
            [dy / l, -dx / l]
        })
        .collect();

    let mut sewing = Sewing::new(1e-5, true, true, true, false);
    let mut bot_edges = Vec::with_capacity(2 * n);
    let mut top_edges = Vec::with_capacity(2 * n);

    for k in 0..n {
        let c = centres[k];
        let nin = normals[(k + n - 1) % n];
        let nout = normals[k];
        let a0 = nin[1].atan2(nin[0]);
        let mut a1 = nout[1].atan2(nout[0]);
        while a1 <= a0 {
            a1 += TAU;
        }
        let ax3 = Ax3::new(Pnt::new(c[0], c[1], z0), Dir::DZ, Dir::DX)?;
        let cone_surf: HSurface = Arc::new(Surface::Cone(ConicalSurface::new(
            ax3,
            -draft_rad,
            r0,
        )?));
        let cone_face = MakeFace::surface_bounds(&cone_surf, a0, a1, 0.0, v_len, 1e-7)?
            .face_result()?
            .clone();
        sewing.add(cone_face.as_shape())?;

        let c_bot: HCurve = Arc::new(Curve::Circle(Circle::new(
            Ax2::new(Pnt::new(c[0], c[1], z0), Dir::DZ, Dir::DX)?,
            r0,
        )?));
        bot_edges.push(MakeEdge::curve_params(&c_bot, a0, a1)?.edge()?.clone());
        let c_top: HCurve = Arc::new(Curve::Circle(Circle::new(
            Ax2::new(Pnt::new(c[0], c[1], z1), Dir::DZ, Dir::DX)?,
            r1,
        )?));
        top_edges.push(MakeEdge::curve_params(&c_top, a0, a1)?.edge()?.clone());

        let c_next = centres[(k + 1) % n];
        let p00 = Pnt::new(c[0] + r0 * nout[0], c[1] + r0 * nout[1], z0);
        let p10 = Pnt::new(c_next[0] + r0 * nout[0], c_next[1] + r0 * nout[1], z0);
        let p11 = Pnt::new(c_next[0] + r1 * nout[0], c_next[1] + r1 * nout[1], z1);
        let p01 = Pnt::new(c[0] + r1 * nout[0], c[1] + r1 * nout[1], z1);
        sewing.add(polygon_face(&[p00, p10, p11, p01])?.as_shape())?;

        bot_edges.push(MakeEdge::from_points(&p00, &p10)?.edge()?.clone());
        top_edges.push(MakeEdge::from_points(&p01, &p11)?.edge()?.clone());
    }

    let bot_w = MakeWire::from_edges(&bot_edges)?.wire()?.clone();
    let bot_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z0),
        Dir::DZ,
        Dir::DX,
    )?)));
    sewing.add(
        MakeFace::surface_wire(&bot_pl, &bot_w, true)?
            .face_result()?
            .as_shape(),
    )?;

    let top_w = MakeWire::from_edges(&top_edges)?.wire()?.clone();
    let top_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z1),
        Dir::DZ,
        Dir::DX,
    )?)));
    sewing.add(
        MakeFace::surface_wire(&top_pl, &top_w, true)?
            .face_result()?
            .as_shape(),
    )?;

    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal("drafted_rounded_convex: sewing produced no shell".into()));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn recess_corner(centres: &[[f64; 2]], k: usize) -> Result<Shape, Refusal> {
    let n = centres.len();
    let t = FEATURE_DRAFT.to_radians().tan();
    let (r, ceiling, low) = (8.0, -330.0, -360.0);
    let rho = r * (1.0 + t * t).sqrt() - r + (ceiling - r - low) * t;
    let normal = |a: [f64; 2], b: [f64; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        [d[1] / l, -d[0] / l, 0.0]
    };
    let c = centres[k];
    let nin = normal(centres[(k + n - 1) % n], c);
    let nout = normal(c, centres[(k + 1) % n]);
    let turn = cross(nin, nout)[2].atan2(dot(nin, nout));
    let plane_n = cross(nin, [0.0, 0.0, 1.0]);
    let at = |s: f64, z: f64| Pnt::new(c[0] + s * nin[0], c[1] + s * nin[1], z);
    let (zc, cone_top) = (ceiling - r, r - (ceiling - low) * t);
    let (th_c, th_a) = (t.atan(), (rho / r).acos());
    // Ax2(origin, plane_n = nin × Z, x_dir = nin) has y_dir = (nin × Z) × nin = +Z!
    let ax2 = Ax2::new(at(-rho, zc), dir(plane_n)?, dir(nin)?)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    let tangent = at(-rho + r * th_c.cos(), zc + r * th_c.sin());
    let crossing = at(0.0, zc + r * th_a.sin());
    let edges = vec![
        MakeEdge::curve_params(&circ, th_c, th_a)?.edge()?.clone(),
        MakeEdge::from_points(&crossing, &at(0.0, ceiling))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&at(0.0, ceiling), &at(cone_top, ceiling))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&at(cone_top, ceiling), &tangent)?
            .edge()?
            .clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        at(0.0, ceiling),
        dir(plane_n)?,
        dir(nin)?,
    )?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    revolve(
        face.as_shape(),
        Ax1::new(Pnt::new(c[0], c[1], 0.0), Dir::DZ),
        turn,
    )
}

fn recess() -> Result<Shape, Refusal> {
    let centres = [
        [82.0, 168.0],
        [82.0, 351.9332],
        [50.4649, 412.0],
        [-50.4649, 412.0],
        [-82.0, 351.9332],
        [-82.0, 168.0],
    ];
    let draft = FEATURE_DRAFT.to_radians();
    let t = draft.tan();
    let r = 8.0;
    let (ceiling, low) = (-330.0, -360.0);
    let r_start = r + 5.0 * t;
    let mut tool = drafted_rounded_convex(&centres, r_start, low - 5.0, ceiling, draft)?;

    // Exact straight ceiling R8 convex rounds between each corner pair
    let rho = r * (1.0 + t * t).sqrt() - r + (ceiling - r - low) * t;
    let zc = ceiling - r;
    let wall_top = r - (ceiling - low) * t;
    let th_c = t.atan();
    let n = centres.len();
    for k in 0..n {
        let a = centres[k];
        let b = centres[(k + 1) % n];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let l = dx.hypot(dy);
        let d_dir = [dx / l, dy / l, 0.0];
        let m = [dy / l, -dx / l, 0.0]; // outward horizontal normal
        let plane_n = cross(m, [0.0, 0.0, 1.0]); // = -d_dir
        let at = |s: f64, z: f64| Pnt::new(a[0] + s * m[0], a[1] + s * m[1], z);
        let ax2 = Ax2::new(at(-rho, zc), dir(plane_n)?, dir(m)?)?;
        let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
        let tangent = at(-rho + r * th_c.cos(), zc + r * th_c.sin());
        let top_tan = at(-rho, ceiling);
        let top_out = at(wall_top + 1.0, ceiling + 0.5);
        let edges = vec![
            MakeEdge::curve_params(&circ, th_c, FRAC_PI_2)?
                .edge()?
                .clone(),
            MakeEdge::from_points(&top_tan, &top_out)?.edge()?.clone(),
            MakeEdge::from_points(&top_out, &tangent)?.edge()?.clone(),
        ];
        let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
        let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
            at(0.0, ceiling),
            dir(plane_n)?,
            dir(m)?,
        )?)));
        let face = MakeFace::surface_wire(&pl, &wire, true)?
            .face_result()?
            .clone();
        let strip = extrude(
            face.as_shape(),
            Vec3::new(d_dir[0] * l, d_dir[1] * l, d_dir[2] * l),
        )?;
        tool = cut(&tool, &strip)?;
    }
    for k in 0..n {
        tool = cut(&tool, &recess_corner(&centres, k)?)?;
    }
    Ok(tool)
}

fn round_polygon_prism(
    circles: &[([f64; 2], f64)],
    z0: f64,
    dz: f64,
) -> Result<Shape, Refusal> {
    let n = circles.len();
    let normals: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let ((c0, r0), (c1, r1)) = (circles[k], circles[(k + 1) % n]);
            let d = [c1[0] - c0[0], c1[1] - c0[1]];
            let l = d[0].hypot(d[1]);
            let (t, n0) = ([d[0] / l, d[1] / l], [d[1] / l, -d[0] / l]);
            let s = -(r1 - r0) / l;
            let c = (1.0 - s * s).sqrt();
            [c * n0[0] + s * t[0], c * n0[1] + s * t[1]]
        })
        .collect();
    let mut edges = Vec::with_capacity(2 * n);
    for k in 0..n {
        let (c, r) = circles[k];
        let nin = normals[(k + n - 1) % n];
        let nout = normals[k];
        let a0 = nin[1].atan2(nin[0]);
        let mut a1 = nout[1].atan2(nout[0]);
        while a1 <= a0 {
            a1 += TAU;
        }
        let ax2 = Ax2::new(Pnt::new(c[0], c[1], z0), Dir::DZ, Dir::DX)?;
        let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
        edges.push(MakeEdge::curve_params(&circ, a0, a1)?.edge()?.clone());
        let (c1, r1) = circles[(k + 1) % n];
        edges.push(
            MakeEdge::from_points(
                &Pnt::new(c[0] + r * nout[0], c[1] + r * nout[1], z0),
                &Pnt::new(c1[0] + r1 * nout[0], c1[1] + r1 * nout[1], z0),
            )?
            .edge()?
            .clone(),
        );
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z0),
        Dir::DZ,
        Dir::DX,
    )?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    extrude(face.as_shape(), Vec3::new(0.0, 0.0, dz))
}

fn slot() -> Result<Shape, Refusal> {
    let c = |x: f64, y: f64| ([x, y], 15.0);
    let rect = round_polygon_prism(
        &[c(20.0, 211.0), c(20.0, 361.0), c(-20.0, 361.0), c(-20.0, 211.0)],
        -340.0,
        60.0,
    )?;
    let circ = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 286.0, -340.0), Dir::DZ),
        60.0,
        60.0,
    )?;
    fuse(&rect, &circ)
}

fn groove() -> Result<Shape, Refusal> {
    let pts = |r: f64| {
        [
            ([91.0, 159.0], r),
            ([91.0, 354.1521], r),
            ([55.9048, 421.0], r),
            ([-55.9048, 421.0], r),
            ([-91.0, 354.1521], r),
            ([-91.0, 159.0], r),
        ]
    };
    let outer = round_polygon_prism(&pts(18.0), -365.0, 13.0)?;
    let inner = round_polygon_prism(&pts(10.0), -366.0, 15.0)?;
    cut(&outer, &inner)
}

fn bores() -> Result<Vec<Shape>, Refusal> {
    let end = [
        [-10.0, 0.0],
        [-10.0, 60.0],
        [8.0, 60.0],
        [8.0, 20.0],
        [57.0, 20.0],
        [57.0, 37.5],
        [65.0, 37.5],
        [65.0, 57.5],
        [100.0, 57.5],
        [100.0, 0.0],
    ];
    let side = [
        [-10.0, 0.0],
        [-10.0, 50.0],
        [8.0, 50.0],
        [8.0, 26.0],
        [40.0, 26.0],
        [40.0, 57.5],
        [75.0, 57.5],
        [75.0, 0.0],
    ];
    Ok(vec![
        turned([0.0, -40.0, -140.0], [0.0, 1.0, 0.0], &end)?,
        turned([0.0, 820.0, -140.0], [0.0, -1.0, 0.0], &end)?,
        turned([265.0, 200.0, -185.0], [-1.0, 0.0, 0.0], &side)?,
        turned([-265.0, 200.0, -185.0], [1.0, 0.0, 0.0], &side)?,
    ])
}

fn lug_holes() -> Result<Vec<Shape>, Refusal> {
    let mut out = Vec::new();
    for l in lugs() {
        for h in l.holes {
            for x in [h[0], -h[0]] {
                out.push(turned(
                    [x, h[1], 50.0],
                    [0.0, 0.0, -1.0],
                    &[
                        [0.0, 0.0],
                        [0.0, 11.0],
                        [91.0, 11.0],
                        [91.0, 30.0],
                        [120.0, 30.0],
                        [120.0, 0.0],
                    ],
                )?);
            }
        }
    }
    Ok(out)
}

fn holes() -> Result<Vec<Shape>, Refusal> {
    let mut out = Vec::new();
    let top = [
        [35.0, 20.0],
        [110.0, 20.0],
        [185.0, 20.0],
        [35.0, 760.0],
        [110.0, 760.0],
        [230.0, 60.0],
        [230.0, 135.0],
        [230.0, 210.0],
        [230.0, 285.0],
        [230.0, 360.0],
        [207.0, 435.0],
        [169.0, 500.0],
        [155.0, 560.0],
        [155.0, 635.0],
        [155.0, 710.0],
    ];
    for p in top {
        for x in [p[0], -p[0]] {
            out.push(drilled_hole([x, p[1], 0.0], [0.0, 0.0, -1.0], 5.05, 30.0)?);
        }
    }
    for p in [[216.0, 25.0], [-150.0, 755.0]] {
        out.push(drilled_hole([p[0], p[1], 0.0], [0.0, 0.0, -1.0], 6.0, 25.0)?);
    }
    let side = [
        [112.0, -185.0],
        [288.0, -185.0],
        [126.83, -145.0],
        [126.83, -225.0],
        [171.1, -117.0],
        [171.1, -253.0],
        [228.9, -117.0],
        [228.9, -253.0],
        [273.17, -145.0],
        [273.17, -225.0],
    ];
    for p in side {
        out.push(drilled_hole(
            [265.0, p[0], p[1]],
            [-1.0, 0.0, 0.0],
            4.19,
            25.0,
        )?);
        out.push(drilled_hole(
            [-265.0, p[0], p[1]],
            [1.0, 0.0, 0.0],
            4.19,
            25.0,
        )?);
    }
    let foot = [
        [122.0, 128.0],
        [122.0, 176.0],
        [122.0, 224.0],
        [122.0, 272.0],
        [122.0, 320.0],
        [122.0, 361.795],
        [25.0, 128.0],
        [74.0, 128.0],
        [25.0, 452.0],
        [74.6423, 452.0],
        [97.9523, 407.6],
    ];
    for p in foot {
        for x in [p[0], -p[0]] {
            out.push(drilled_hole([x, p[1], -360.0], [0.0, 0.0, 1.0], 4.19, 25.0)?);
        }
    }
    Ok(out)
}

fn cut_all(mut body: Shape, tools: &[Shape]) -> Result<Shape, Refusal> {
    for t in tools {
        body = cut(&body, t)?;
    }
    Ok(body)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut body = hollow()?;
    for l in &lugs() {
        body = lugged(body, l)?;
    }
    body = side_padded(body)?;
    body = end_padded(body)?;
    body = footed(body)?;
    body = cut_all(body, &[recess()?, slot()?, groove()?])?;
    let mut all_bores = bores()?;
    all_bores.extend(lug_holes()?);
    body = cut_all(body, &all_bores)?;
    body = cut_all(body, &holes()?)?;
    Ok(body)
}
