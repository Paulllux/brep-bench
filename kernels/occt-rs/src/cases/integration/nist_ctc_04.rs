//! NIST CTC-04: machined flanged plate with 30 countersunk bolt holes, 2 dowel holes, ball-end
//! milled top pockets and under-body pockets with 45° mouth chamfers, front slot, two grooved &
//! drilled lower bosses, and two 22° leaning drilled/counterbored bosses.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepbuilder2::modifier::Transform;
use occt_geom::{
    Circle, ConicalSurface, Curve, CylindricalSurface, HCurve, HSurface, Plane, SphericalSurface,
    Surface, ToroidalSurface,
};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Trsf, Vec3};
use occt_offset::JoinType;
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::sync::Arc;

const POINT: f64 = 59.0;

const PLATE_PLAN: [[f64; 2]; 8] = [
    [-250.0, 0.0],
    [250.0, 0.0],
    [250.0, 400.0],
    [175.0, 530.0],
    [175.0, 780.0],
    [-175.0, 780.0],
    [-175.0, 530.0],
    [-250.0, 400.0],
];
const PLATE_CORNER: f64 = 25.0;
const PLATE: f64 = 30.0;

const BODY_INSET: f64 = 55.0;
const BODY_CORNER: f64 = 13.0;
const BODY_FLOOR: f64 = -40.0;
const BODY_ROUND: f64 = 5.0;

const BOLTS: [[f64; 2]; 15] = [
    [35.0, 20.0],
    [110.0, 20.0],
    [185.0, 20.0],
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
    [110.0, 760.0],
    [35.0, 760.0],
];
const BOLT: f64 = 7.0;
const COUNTERSINK: f64 = 10.0;

const DOWELS: [[f64; 2]; 2] = [[223.588, 25.0], [-148.588, 752.095]];
const DOWEL: f64 = 6.05;
const DOWEL_DEPTH: f64 = 15.0;

fn top_pocket_walls() -> [[f64; 2]; 6] {
    let (x, y) = (115.0, 491.987169669);
    [
        [40.0, 87.702],
        [180.0, 87.702],
        [180.0, y - (180.0 - x) * 130.0 / 75.0],
        [x, y],
        [x, 687.702],
        [40.0, 687.702],
    ]
}
const TOP_FLOOR: f64 = 14.189;
const MILL: f64 = 5.0;

const UNDER_POCKET: [[f64; 2]; 6] = [
    [79.0, 273.0],
    [154.0, 273.0],
    [154.0, 338.0],
    [132.0, 403.0],
    [101.0, 403.0],
    [79.0, 338.0],
];
const UNDER_CEILING: f64 = -13.75;
const UNDER_CHAMFER: f64 = 5.0;

const SLOT: f64 = 25.0;
const SLOT_END: f64 = 205.0;
const SLOT_CEILING: f64 = -14.875;
const SLOT_ROUND: f64 = 2.5;

const LOWER: [f64; 4] = [40.0, 305.0, 455.0, -90.0];
const LOWER_PITCH: f64 = 200.0;
const LOWER_CORNER: f64 = 4.0;
const LOWER_ROOT: f64 = 4.0;
const GROOVE: f64 = 12.5;
const GROOVE_TOP: f64 = -65.0;
const LOWER_HOLES: [[f64; 2]; 6] = [
    [26.25, 335.0],
    [26.25, 380.0],
    [26.25, 425.0],
    [-26.25, 335.0],
    [-26.25, 380.0],
    [-26.25, 425.0],
];
const LOWER_HOLE: f64 = 3.325;
const LOWER_HOLE_DEPTH: f64 = 25.0;
const CROSS_HOLE: [f64; 3] = [402.5, -78.0, 5.0];

const LEAN_SIDES: [f64; 2] = [65.0, 125.0];
const LEAN_END: f64 = 105.0;
const LEAN_FROM: f64 = 225.0;
const LEAN: f64 = 22.0;
const LEAN_ROOT: f64 = 5.0;
const LEAN_HOLES: [(f64, &[(f64, f64)]); 4] = [
    (0.0, &[(5.1, 30.0)]),
    (30.0, &[(10.0, 20.0), (6.0, 40.0)]),
    (65.0, &[(10.0, 20.0), (6.0, 40.0)]),
    (95.0, &[(5.1, 30.0)]),
];

type Corner = ([f64; 2], f64);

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

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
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
    let half_w = 1200.0;
    let depth = 2400.0;
    let corner = Pnt::new(
        on[0] - half_w * (vx.x() + vy.x()),
        on[1] - half_w * (vx.y() + vy.y()),
        on[2] - half_w * (vx.z() + vy.z()),
    );
    let h = box_axes(Ax2::new(corner, n, *vx)?, 2.0 * half_w, 2.0 * half_w, depth)?;
    common(shape, &h)
}

fn rounded(corners: &[[f64; 2]], r: f64) -> Vec<Corner> {
    corners.iter().map(|&p| (p, r)).collect()
}

fn convex(corners: &[[f64; 2]], k: usize) -> bool {
    let n = corners.len();
    let (a, p, b) = (corners[(k + n - 1) % n], corners[k], corners[(k + 1) % n]);
    (p[0] - a[0]) * (b[1] - p[1]) - (p[1] - a[1]) * (b[0] - p[0]) > 0.0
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

/// Build planar face in `z = z` from sharp vertices with per-corner fillet radii.
fn rounded_outline_edges(corners: &[Corner], z: f64) -> Result<Vec<Edge>, Refusal> {
    let n = corners.len();
    let along = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let ends: Vec<([f64; 2], [f64; 2], Option<([f64; 2], f64, f64, bool)>)> = (0..n)
        .map(|k| {
            let (p, r) = corners[k];
            if r <= 0.0 {
                return (p, p, None);
            }
            let d1 = along(corners[(k + n - 1) % n].0, p);
            let d2 = along(p, corners[(k + 1) % n].0);
            let turn = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
            let t = r * (turn.abs() / 2.0).tan();
            let s = [p[0] - d1[0] * t, p[1] - d1[1] * t];
            let e = [p[0] + d2[0] * t, p[1] + d2[1] * t];
            let toward = if turn > 0.0 {
                [-d1[1], d1[0]]
            } else {
                [d1[1], -d1[0]]
            };
            let c = [s[0] + toward[0] * r, s[1] + toward[1] * r];
            let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
            let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
            (s, e, Some((c, a0, a1, turn > 0.0)))
        })
        .collect();

    let mut edges = Vec::new();
    for k in 0..n {
        let (_, e, arc) = ends[k];
        if let Some((c, a0, a1, ccw)) = arc {
            let r = corners[k].1;
            let ax2 = Ax2::new(Pnt::new(c[0], c[1], z), Dir::DZ, Dir::DX)?;
            let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
            let edge = if ccw {
                let d = (a1 - a0).rem_euclid(TAU);
                MakeEdge::curve_params(&circ, a0, a0 + d)?.edge()?.clone()
            } else {
                let d = (a0 - a1).rem_euclid(TAU);
                MakeEdge::curve_params(&circ, a1, a1 + d)?
                    .edge()?
                    .clone()
                    .reversed()
            };
            edges.push(edge);
        }
        let s = ends[(k + 1) % n].0;
        if (s[0] - e[0]).hypot(s[1] - e[1]) > 1e-12 {
            edges.push(
                MakeEdge::from_points(&Pnt::new(e[0], e[1], z), &Pnt::new(s[0], s[1], z))?
                    .edge()?
                    .clone(),
            );
        }
    }
    Ok(edges)
}

fn prism_xy(edges: &[Edge], z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let wire = MakeWire::from_edges(edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z0),
        Dir::DZ,
        Dir::DX,
    )?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    extrude(face.as_shape(), Vec3::new(0.0, 0.0, z1 - z0))
}

fn inside_plate(x: f64, y: f64, margin: f64) -> bool {
    let ax = x.abs();
    if y <= margin || y >= 780.0 - margin || ax >= 250.0 - margin {
        return false;
    }
    if y > 530.0 {
        return ax < 175.0 - margin;
    }
    let slant = (130.0 * (ax - 175.0) + 75.0 * (y - 530.0)) / 130.0_f64.hypot(75.0);
    slant < -margin
}

fn plate_and_body() -> Result<Shape, Refusal> {
    let plate = prism_xy(
        &rounded_outline_edges(&rounded(&PLATE_PLAN, PLATE_CORNER), 0.0)?,
        0.0,
        PLATE,
    )?;
    let body_plan = rounded(&inset(&PLATE_PLAN, BODY_INSET), BODY_CORNER);
    let body_raw = prism_xy(
        &rounded_outline_edges(&body_plan, BODY_FLOOR)?,
        BODY_FLOOR,
        0.0,
    )?;
    let floor_edges: Vec<Edge> = all_edges(&body_raw)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| (m.z() - BODY_FLOOR).abs() < 1e-2))
        .collect();
    let body = fillet_edges(&body_raw, &floor_edges, BODY_ROUND)?;
    let part = fuse(&plate, &body)?;
    let root_edges: Vec<Edge> = all_edges(&part)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|m| m.z().abs() < 1e-2 && inside_plate(m.x(), m.y(), 20.0))
        })
        .collect();
    fillet_edges(&part, &root_edges, BODY_ROUND)
}

/// Exact zero-boolean sewn ball-end-milled pocket solid (planes + cylinders + spheres + tori).
fn milled_sewn(walls: &[[f64; 2]], r: f64, end: f64, open: f64) -> Result<Shape, Refusal> {
    let up = open > end;
    let sgn = if up { 1.0 } else { -1.0 };
    let zc = end + sgn * r;
    let z_wall_lo = zc.min(open);
    let wall_h = (open - zc).abs();

    let path = inset(walls, r);
    let n = path.len();
    let path_corners: Vec<Corner> = (0..n)
        .map(|k| (path[k], if convex(&path, k) { 0.0 } else { 2.0 * r }))
        .collect();

    let along = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };

    let mut sewing = Sewing::new(1e-5, true, true, true, false);

    // 1. Open cap face at z = open
    let open_edges = rounded_outline_edges(&rounded(walls, r), open)?;
    let open_wire = MakeWire::from_edges(&open_edges)?.wire()?.clone();
    let open_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, open),
        Dir::DZ,
        Dir::DX,
    )?)));
    sewing.add(
        MakeFace::surface_wire(&open_pl, &open_wire, true)?
            .face_result()?
            .as_shape(),
    )?;

    // 2. Floor cap face at z = end
    let floor_edges = rounded_outline_edges(&path_corners, end)?;
    let floor_wire = MakeWire::from_edges(&floor_edges)?.wire()?.clone();
    let floor_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, end),
        Dir::DZ,
        Dir::DX,
    )?)));
    sewing.add(
        MakeFace::surface_wire(&floor_pl, &floor_wire, true)?
            .face_result()?
            .as_shape(),
    )?;

    // 3. Corner faces (vertical cylinders + spheres for convex, vertical cylinders + tori for reflex)
    let mut starts = vec![[0.0; 2]; n];
    let mut ends_pt = vec![[0.0; 2]; n];
    for k in 0..n {
        let p = path[k];
        let d1 = along(path[(k + n - 1) % n], p);
        let d2 = along(p, path[(k + 1) % n]);
        let turn = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
        let nin = [d1[1], -d1[0]];
        let nout = [d2[1], -d2[0]];
        if turn > 0.0 {
            starts[k] = p;
            ends_pt[k] = p;
            let a0 = nin[1].atan2(nin[0]);
            let mut a1 = nout[1].atan2(nout[0]);
            while a1 <= a0 {
                a1 += TAU;
            }
            let cyl_s: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
                Ax3::new(Pnt::new(p[0], p[1], z_wall_lo), Dir::DZ, Dir::DX)?,
                r,
            )?));
            sewing.add(
                MakeFace::surface_bounds(&cyl_s, a0, a1, 0.0, wall_h, 1e-7)?
                    .face_result()?
                    .as_shape(),
            )?;
            let sph_s: HSurface = Arc::new(Surface::Sphere(SphericalSurface::new(
                Ax3::new(Pnt::new(p[0], p[1], zc), Dir::DZ, Dir::DX)?,
                r,
            )?));
            let (v0, v1) = if up { (-FRAC_PI_2, 0.0) } else { (0.0, FRAC_PI_2) };
            sewing.add(
                MakeFace::surface_bounds(&sph_s, a0, a1, v0, v1, 1e-7)?
                    .face_result()?
                    .as_shape(),
            )?;
        } else {
            let cr = 2.0 * r;
            let t = cr * (turn.abs() / 2.0).tan();
            let s = [p[0] - d1[0] * t, p[1] - d1[1] * t];
            let e = [p[0] + d2[0] * t, p[1] + d2[1] * t];
            starts[k] = s;
            ends_pt[k] = e;
            let c = [s[0] + nin[0] * cr, s[1] + nin[1] * cr];
            let a0 = (-nout[1]).atan2(-nout[0]);
            let mut a1 = (-nin[1]).atan2(-nin[0]);
            while a1 <= a0 {
                a1 += TAU;
            }
            let cyl_s: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
                Ax3::new(Pnt::new(c[0], c[1], z_wall_lo), Dir::DZ, Dir::DX)?,
                r,
            )?));
            sewing.add(
                MakeFace::surface_bounds(&cyl_s, a0, a1, 0.0, wall_h, 1e-7)?
                    .face_result()?
                    .as_shape(),
            )?;
            let tor_s: HSurface = Arc::new(Surface::Torus(ToroidalSurface::new(
                Ax3::new(Pnt::new(c[0], c[1], zc), Dir::DZ, Dir::DX)?,
                cr,
                r,
            )?));
            let (v0, v1) = if up { (PI, 1.5 * PI) } else { (FRAC_PI_2, PI) };
            sewing.add(
                MakeFace::surface_bounds(&tor_s, a0, a1, v0, v1, 1e-7)?
                    .face_result()?
                    .as_shape(),
            )?;
        }
    }

    // 4. Straight wall quads and horizontal quarter-cylinder floor fillets
    for k in 0..n {
        let a = ends_pt[k];
        let b = starts[(k + 1) % n];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy);
        if len <= 1e-6 {
            continue;
        }
        let d = [dx / len, dy / len, 0.0];
        let out = [dy / len, -dx / len, 0.0];
        let p00 = Pnt::new(a[0] + r * out[0], a[1] + r * out[1], zc);
        let p10 = Pnt::new(b[0] + r * out[0], b[1] + r * out[1], zc);
        let p11 = Pnt::new(b[0] + r * out[0], b[1] + r * out[1], open);
        let p01 = Pnt::new(a[0] + r * out[0], a[1] + r * out[1], open);
        sewing.add(polygon_face(&[p00, p10, p11, p01])?.as_shape())?;

        let hcyl_s: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
            Ax3::new(Pnt::new(a[0], a[1], zc), dir(d)?, dir(out)?)?,
            r,
        )?));
        let (u0, u1) = if up { (0.0, FRAC_PI_2) } else { (-FRAC_PI_2, 0.0) };
        sewing.add(
            MakeFace::surface_bounds(&hcyl_s, u0, u1, 0.0, len, 1e-7)?
                .face_result()?
                .as_shape(),
        )?;
    }

    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal("milled_sewn: sewing produced no shell".into()));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn milled(walls: &[[f64; 2]], r: f64, end: f64, open: f64) -> Result<Shape, Refusal> {
    milled_sewn(walls, r, end, open)
}

/// Exact drafted convex rounded-polygon solid (planar sides + conical corner bands + planar caps).
/// `centres` are the corner circle centres (CCW), `r0` is the corner radius at `z0`, shrinking
/// linearly at `draft_rad` upward to `r1 = r0 - (z1 - z0) * tan(draft_rad)` at `z1`.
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
        // Conical corner face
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

        // Bottom & top arcs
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

        // Straight planar side quad from corner k to k+1
        let c_next = centres[(k + 1) % n];
        let p00 = Pnt::new(c[0] + r0 * nout[0], c[1] + r0 * nout[1], z0);
        let p10 = Pnt::new(c_next[0] + r0 * nout[0], c_next[1] + r0 * nout[1], z0);
        let p11 = Pnt::new(c_next[0] + r1 * nout[0], c_next[1] + r1 * nout[1], z1);
        let p01 = Pnt::new(c[0] + r1 * nout[0], c[1] + r1 * nout[1], z1);
        let quad = polygon_face(&[p00, p10, p11, p01])?;
        sewing.add(quad.as_shape())?;

        bot_edges.push(MakeEdge::from_points(&p00, &p10)?.edge()?.clone());
        top_edges.push(MakeEdge::from_points(&p01, &p11)?.edge()?.clone());
    }

    let bot_w = MakeWire::from_edges(&bot_edges)?.wire()?.clone();
    let bot_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z0),
        Dir::DZ,
        Dir::DX,
    )?)));
    let bot_f = MakeFace::surface_wire(&bot_pl, &bot_w, true)?
        .face_result()?
        .clone();
    sewing.add(bot_f.as_shape())?;

    let top_w = MakeWire::from_edges(&top_edges)?.wire()?.clone();
    let top_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z1),
        Dir::DZ,
        Dir::DX,
    )?)));
    let top_f = MakeFace::surface_wire(&top_pl, &top_w, true)?
        .face_result()?
        .clone();
    sewing.add(top_f.as_shape())?;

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

fn under_pocket() -> Result<Shape, Refusal> {
    let pocket = milled(
        &UNDER_POCKET,
        MILL,
        UNDER_CEILING,
        BODY_FLOOR - 2.0 * UNDER_CHAMFER,
    )?;
    let past = UNDER_CHAMFER + 1.0;
    // The corner circle centres of rounded(inset(UNDER_POCKET, -past), MILL + past)
    // are identically inset(UNDER_POCKET, MILL)!
    let centres = inset(&UNDER_POCKET, MILL);
    let chamfer = drafted_rounded_convex(
        &centres,
        MILL + past,
        BODY_FLOOR - 1.0,
        BODY_FLOOR - 1.0 + past,
        FRAC_PI_4,
    )?;
    fuse(&pocket, &chamfer)
}

fn slot() -> Result<Shape, Refusal> {
    let w = SLOT;
    let z0 = BODY_FLOOR - 2.0 * SLOT_ROUND;
    let z1 = SLOT_CEILING;
    let ax2 = Ax2::new(Pnt::new(0.0, SLOT_END, z0), Dir::DZ, Dir::DX)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, w)?));
    let edges = vec![
        MakeEdge::from_points(&Pnt::new(-w, 40.0, z0), &Pnt::new(w, 40.0, z0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(w, 40.0, z0), &Pnt::new(w, SLOT_END, z0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&circ, 0.0, PI)?.edge()?.clone(),
        MakeEdge::from_points(&Pnt::new(-w, SLOT_END, z0), &Pnt::new(-w, 40.0, z0))?
            .edge()?
            .clone(),
    ];
    let raw = prism_xy(&edges, z0, z1)?;
    let top_edges: Vec<Edge> = all_edges(&raw)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| (m.z() - z1).abs() < 1e-2))
        .collect();
    fillet_edges(&raw, &top_edges, SLOT_ROUND)
}

fn turned(entry: [f64; 3], axis: [f64; 3], meridian: &[[f64; 2]]) -> Result<Shape, Refusal> {
    let a = unit(axis);
    let side = if a[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(cross(a, side), a));
    let pts: Vec<Pnt> = meridian
        .iter()
        .map(|&[r, s]| pnt(add(add(entry, scale(a, s)), scale(u, r))))
        .collect();
    let face = polygon_face(&pts)?;
    revolve(face.as_shape(), Ax1::new(pnt(entry), dir(a)?), TAU)
}

fn drilled(bores: &[(f64, f64)]) -> Vec<[f64; 2]> {
    let mut m = vec![[0.0, -1.0]];
    let (mut depth, mut radius) = (-1.0, 0.0);
    for &(r, d) in bores {
        m.push([r, depth]);
        m.push([r, d]);
        (depth, radius) = (d, r);
    }
    m.push([0.0, depth + radius / POINT.to_radians().tan()]);
    m
}

/// Concave quarter-round prism swept along `sweep` from `p0`, with horizontal leg `out` and
/// downward leg `down` (both unit vectors, orthogonal to `sweep`).
fn concave_strip(
    p0: [f64; 3],
    out: [f64; 3],
    down: [f64; 3],
    r: f64,
    sweep: [f64; 3],
) -> Result<Shape, Refusal> {
    let n = unit(cross(down, out));
    let a = add(p0, scale(out, r));
    let b = add(p0, scale(down, r));
    let c = add(a, scale(down, r));
    let ax2 = Ax2::new(pnt(c), dir(n)?, dir(scale(down, -1.0))?)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    let e0 = MakeEdge::from_points(&pnt(p0), &pnt(a))?.edge()?.clone();
    let e1 = MakeEdge::curve_params(&circ, 0.0, FRAC_PI_2)?.edge()?.clone();
    let e2 = MakeEdge::from_points(&pnt(b), &pnt(p0))?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e0, e1, e2])?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        pnt(p0),
        dir(n)?,
        dir(out)?,
    )?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    extrude(face.as_shape(), Vec3::new(sweep[0], sweep[1], sweep[2]))
}

/// Concave torus sector fillet around a vertical cylinder of radius `r_boss` centered at `(cx, cy)`
/// meeting the horizontal floor `z = z_floor` from below (`z <= z_floor`), swept from `a0` by `da`.
fn concave_torus_arc(
    cx: f64,
    cy: f64,
    z_floor: f64,
    r_boss: f64,
    r_fillet: f64,
    a0: f64,
    da: f64,
) -> Result<Shape, Refusal> {
    let (s, c) = a0.sin_cos();
    let u = [c, s, 0.0];
    let v = [0.0, 0.0, 1.0];
    let n = cross(u, v); // [s, -c, 0]
    let pt = |rad: f64, z: f64| Pnt::new(cx + rad * c, cy + rad * s, z);
    let center = pt(r_boss + r_fillet, z_floor - r_fillet);
    let ax2 = Ax2::new(center, dir(n)?, dir(u)?)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r_fillet)?));
    // Circle(center, n, u) has y_dir = n × u = +Z.
    // theta = PI/2 -> (r_boss + r_fillet, z_floor)
    // theta = PI   -> (r_boss, z_floor - r_fillet)
    let e0 = MakeEdge::from_points(&pt(r_boss, z_floor), &pt(r_boss + r_fillet, z_floor))?
        .edge()?
        .clone();
    let e1 = MakeEdge::curve_params(&circ, FRAC_PI_2, PI)?.edge()?.clone();
    let e2 = MakeEdge::from_points(&pt(r_boss, z_floor - r_fillet), &pt(r_boss, z_floor))?
        .edge()?
        .clone();
    let wire = MakeWire::from_edges(&[e0, e1, e2])?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        pt(r_boss, z_floor),
        dir(n)?,
        dir(u)?,
    )?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    revolve(
        face.as_shape(),
        Ax1::new(Pnt::new(cx, cy, z_floor), Dir::DZ),
        da,
    )
}

fn lower_boss() -> Result<(Shape, Shape), Refusal> {
    let [w, y0, y1, bottom] = LOWER;
    let corners = rounded(&[[-w, y0], [w, y0], [w, y1], [-w, y1]], LOWER_CORNER);
    let stock = prism_xy(&rounded_outline_edges(&corners, bottom)?, bottom, BODY_FLOOR + 2.0)?;

    // Longitudinal groove
    let (gy, under) = (y0 - 5.0, bottom - 1.0);
    let ax_g = Ax2::new(Pnt::new(0.0, gy, GROOVE_TOP), Dir::DY, Dir::DX)?;
    let cg: HCurve = Arc::new(Curve::Circle(Circle::new(ax_g, GROOVE)?));
    // Ax2(origin, +Y, +X) has y_dir = +Y × +X = -Z, so theta in [-PI, 0] has sin(theta) <= 0 -> +Z!
    let g_edges = vec![
        MakeEdge::from_points(&Pnt::new(-GROOVE, gy, under), &Pnt::new(GROOVE, gy, under))?
            .edge()?
            .clone(),
        MakeEdge::from_points(
            &Pnt::new(GROOVE, gy, under),
            &Pnt::new(GROOVE, gy, GROOVE_TOP),
        )?
        .edge()?
        .clone(),
        MakeEdge::curve_params(&cg, -PI, 0.0)?
            .edge()?
            .clone()
            .reversed(),
        MakeEdge::from_points(
            &Pnt::new(-GROOVE, gy, GROOVE_TOP),
            &Pnt::new(-GROOVE, gy, under),
        )?
        .edge()?
        .clone(),
    ];
    let g_wire = MakeWire::from_edges(&g_edges)?.wire()?.clone();
    let g_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, gy, 0.0),
        Dir::DY,
        Dir::DX,
    )?)));
    let g_face = MakeFace::surface_wire(&g_pl, &g_wire, true)?
        .face_result()?
        .clone();
    let groove = extrude(g_face.as_shape(), Vec3::new(0.0, y1 - y0 + 10.0, 0.0))?;
    let mut boss = cut(&stock, &groove)?;

    for [x, y] in LOWER_HOLES {
        let bore = drilled(&[(LOWER_HOLE, LOWER_HOLE_DEPTH)]);
        let hole = turned([x, y, bottom], [0.0, 0.0, 1.0], &bore)?;
        boss = cut(&boss, &hole)?;
    }
    let [cy, cz, cr] = CROSS_HOLE;
    let across = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-w - 1.0, cy, cz), Dir::DX),
        cr,
        2.0 * w + 2.0,
    )?;
    let boss = cut(&boss, &across)?;

    // Exact analytical R4 root fillet ring around the rounded rectangle at z = BODY_FLOOR
    let rc = LOWER_CORNER;
    let rf = LOWER_ROOT;
    let down = [0.0, 0.0, -1.0];
    let pieces = [
        concave_strip([w, y0 + rc, BODY_FLOOR], [1.0, 0.0, 0.0], down, rf, [0.0, y1 - y0 - 2.0 * rc, 0.0])?,
        concave_strip([-w, y0 + rc, BODY_FLOOR], [-1.0, 0.0, 0.0], down, rf, [0.0, y1 - y0 - 2.0 * rc, 0.0])?,
        concave_strip([-w + rc, y0, BODY_FLOOR], [0.0, -1.0, 0.0], down, rf, [2.0 * (w - rc), 0.0, 0.0])?,
        concave_strip([-w + rc, y1, BODY_FLOOR], [0.0, 1.0, 0.0], down, rf, [2.0 * (w - rc), 0.0, 0.0])?,
        concave_torus_arc(w - rc, y0 + rc, BODY_FLOOR, rc, rf, -FRAC_PI_2, FRAC_PI_2)?,
        concave_torus_arc(w - rc, y1 - rc, BODY_FLOOR, rc, rf, 0.0, FRAC_PI_2)?,
        concave_torus_arc(-w + rc, y1 - rc, BODY_FLOOR, rc, rf, FRAC_PI_2, FRAC_PI_2)?,
        concave_torus_arc(-w + rc, y0 + rc, BODY_FLOOR, rc, rf, PI, FRAC_PI_2)?,
    ];
    let mut root = pieces[0].clone();
    for p in &pieces[1..] {
        root = fuse(&root, p)?;
    }
    Ok((boss, root))
}

fn leaning_boss() -> Result<(Shape, Shape, Vec<Shape>), Refusal> {
    let [x0, x1] = LEAN_SIDES;
    let (c, r) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
    let (far, bottom) = (LEAN_FROM + 15.0, -110.0);
    let ax_arc = Ax2::new(Pnt::new(c, LEAN_END, bottom), Dir::DZ, Dir::DX)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax_arc, r)?));
    let edges = vec![
        MakeEdge::from_points(&Pnt::new(x1, LEAN_END, bottom), &Pnt::new(x1, far, bottom))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(x1, far, bottom), &Pnt::new(x0, far, bottom))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(x0, far, bottom), &Pnt::new(x0, LEAN_END, bottom))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&circ, PI, TAU)?.edge()?.clone(),
    ];
    let stock = prism_xy(&edges, bottom, BODY_FLOOR + 2.0)?;
    let (s, co) = LEAN.to_radians().sin_cos();
    let (on, up) = ([0.0, LEAN_FROM, BODY_FLOOR], [0.0, -s, co]);
    let boss = keep_half(&stock, on, up)?;

    // Exact analytical R5 root fillet around the U-shape, clipped above the 22° leaning face
    let down = [0.0, 0.0, -1.0];
    let r_right = concave_strip(
        [x1, LEAN_END, BODY_FLOOR],
        [1.0, 0.0, 0.0],
        down,
        LEAN_ROOT,
        [0.0, far - LEAN_END, 0.0],
    )?;
    let r_left = concave_strip(
        [x0, LEAN_END, BODY_FLOOR],
        [-1.0, 0.0, 0.0],
        down,
        LEAN_ROOT,
        [0.0, far - LEAN_END, 0.0],
    )?;
    let r_end = concave_torus_arc(c, LEAN_END, BODY_FLOOR, r, LEAN_ROOT, PI, PI)?;
    let root_raw = fuse(&fuse(&r_right, &r_left)?, &r_end)?;
    let root = keep_half(&root_raw, on, up)?;

    let foot = [c, LEAN_END, BODY_FLOOR - (LEAN_FROM - LEAN_END) * s / co];
    let slope = [0.0, co, s];
    let mut holes = Vec::with_capacity(LEAN_HOLES.len());
    for &(along, bores) in &LEAN_HOLES {
        holes.push(turned(add(foot, scale(slope, along)), up, &drilled(bores))?);
    }
    Ok((boss, root, holes))
}

pub fn build() -> Result<Shape, Refusal> {
    let mut part = plate_and_body()?;

    let bolt = turned(
        [0.0, 0.0, PLATE],
        [0.0, 0.0, -1.0],
        &[
            [0.0, -1.0],
            [COUNTERSINK + 1.0, -1.0],
            [BOLT, COUNTERSINK - BOLT],
            [BOLT, PLATE + 1.0],
            [0.0, PLATE + 1.0],
        ],
    )?;
    for [x, y] in BOLTS {
        for sx in [x, -x] {
            let b = translate(&bolt, sx, y, 0.0)?;
            part = cut(&part, &b)?;
        }
    }
    for [x, y] in DOWELS {
        let dowel = turned([x, y, 0.0], [0.0, 0.0, 1.0], &drilled(&[(DOWEL, DOWEL_DEPTH)]))?;
        part = cut(&part, &dowel)?;
    }

    let top = milled(&top_pocket_walls(), MILL, TOP_FLOOR, PLATE + 1.0)?;
    let under = under_pocket()?;
    for pocket in [&top, &under] {
        part = cut(&part, pocket)?;
        part = cut(&part, &mirror_x(pocket)?)?;
    }
    part = cut(&part, &slot()?)?;

    let (lboss, lroot) = lower_boss()?;
    for dy in [0.0, LOWER_PITCH] {
        part = fuse(&part, &translate(&lboss, 0.0, dy, 0.0)?)?;
        part = fuse(&part, &translate(&lroot, 0.0, dy, 0.0)?)?;
    }

    let (rboss, rroot, rholes) = leaning_boss()?;
    for mirrored in [false, true] {
        let place = |s: &Shape| -> Result<Shape, Refusal> {
            if mirrored {
                mirror_x(s)
            } else {
                Ok(s.clone())
            }
        };
        part = fuse(&part, &place(&rboss)?)?;
        part = fuse(&part, &place(&rroot)?)?;
        for h in &rholes {
            part = cut(&part, &place(h)?)?;
        }
    }
    Ok(part)
}
