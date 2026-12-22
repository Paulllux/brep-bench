//! NIST CTC-01: machined dog-bone plate with V-notches, slot notches, 4 lugs with mitred root
//! fillets trimmed by the waist walls, hexagonal boss with chamfered top and mitred foot fillet,
//! through holes/slot/window, and two 118° side drills.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

const TOP: f64 = 0.0;
const UNDER: f64 = -50.0;
const FOOT: f64 = -100.0;

const V_AT: [f64; 2] = [-110.0, 110.0];
const V_TIP: f64 = 10.0;
const V_DEPTH: f64 = 30.0;
const V_FLANK: f64 = PI / 3.0;

const SLOT_AT: [f64; 2] = [150.0, -150.0];
const SLOT_HALF: f64 = 42.5;
const SLOT_DEPTH: f64 = 25.0;
const SLOT_CORNER: f64 = 10.0;

const BOLT: [f64; 2] = [160.0, 45.0];
const BOLT_R: f64 = 12.5;
const LUG_HOLE: [f64; 2] = [325.0, 175.0];
const LUG_HOLE_R: f64 = 17.5;

const OBROUND: [f64; 2] = [-325.0, -245.0];
const OBROUND_R: f64 = 20.0;
const WINDOW: [[f64; 2]; 2] = [[235.0, -25.0], [335.0, 25.0]];
const WINDOW_R: f64 = 10.0;

const LUG_ROUND: f64 = 10.0;

const HEX_FLATS: f64 = 100.0;
const HEX_CORNER: f64 = 57.735;
const HEX_HEIGHT: f64 = 50.0;
const HEX_CHAMFER: f64 = 5.0;
const HEX_ROUND: f64 = 5.0;

const DRILL_X: [f64; 2] = [-30.0, 30.0];
const DRILL_Z: f64 = -25.0;
const DRILL_R: f64 = 10.0;
const DRILL_DEPTH: f64 = 45.0;
const DRILL_POINT: f64 = 118.0 * PI / 180.0;
const FRONT: f64 = -125.0;

type Corner = ([f64; 2], Option<[f64; 2]>);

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

/// Half-space box keeping points with `dot(p - on, keep_normal) >= 0`.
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

/// Shorter circular arc in `z = z` about `c` from `p` to `q`.
fn arc_xy(c: [f64; 2], p: [f64; 2], q: [f64; 2], z: f64) -> Result<Edge, Refusal> {
    let r = (p[0] - c[0]).hypot(p[1] - c[1]);
    let a = (p[1] - c[1]).atan2(p[0] - c[0]);
    let b = (q[1] - c[1]).atan2(q[0] - c[0]);
    let d = (b - a).rem_euclid(TAU);
    let ax2 = Ax2::new(Pnt::new(c[0], c[1], z), Dir::DZ, Dir::DX)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    if d <= PI {
        Ok(MakeEdge::curve_params(&circ, a, a + d)?.edge()?.clone())
    } else {
        Ok(MakeEdge::curve_params(&circ, b, b + TAU - d)?
            .edge()?
            .clone()
            .reversed())
    }
}

fn walk_xy(corners: &[Corner], z: f64) -> Result<Vec<Edge>, Refusal> {
    let n = corners.len();
    let mut edges = Vec::with_capacity(n);
    for k in 0..n {
        let (p, c) = corners[k];
        let q = corners[(k + 1) % n].0;
        match c {
            None => {
                if (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-12 {
                    edges.push(
                        MakeEdge::from_points(&Pnt::new(p[0], p[1], z), &Pnt::new(q[0], q[1], z))?
                            .edge()?
                            .clone(),
                    );
                }
            }
            Some(c) => edges.push(arc_xy(c, p, q, z)?),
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

fn v_notch(x: f64) -> [Corner; 4] {
    let (tip, edge) = (FRONT + V_DEPTH, FRONT);
    let (s, c) = (V_FLANK - FRAC_PI_2).sin_cos();
    let touch = [V_TIP * c, tip - V_TIP * s];
    let out = touch[0] + (touch[1] - edge) / V_FLANK.tan();
    [
        ([x - out, edge], None),
        ([x - touch[0], touch[1]], Some([x, tip])),
        ([x + touch[0], touch[1]], None),
        ([x + out, edge], None),
    ]
}

fn slot_notch(x: f64) -> [Corner; 6] {
    let (edge, floor, r, h) = (-FRONT, -FRONT - SLOT_DEPTH, SLOT_CORNER, SLOT_HALF);
    [
        ([x + h, edge], None),
        ([x + h, floor + r], Some([x + h - r, floor + r])),
        ([x + h - r, floor], None),
        ([x - h + r, floor], Some([x - h + r, floor + r])),
        ([x - h, floor + r], None),
        ([x - h, edge], None),
    ]
}

fn outline() -> Vec<Corner> {
    let mut o: Vec<Corner> = vec![
        ([-400.0, 175.0], None),
        ([-400.0, -175.0], Some([-350.0, -175.0])),
        ([-350.0, -225.0], None),
        ([-300.0, -225.0], Some([-300.0, -175.0])),
        ([-250.0, -175.0], None),
        ([-250.0, -150.0], Some([-225.0, -150.0])),
        ([-225.0, -125.0], None),
    ];
    o.extend(v_notch(V_AT[0]));
    o.extend(v_notch(V_AT[1]));
    o.extend([
        ([225.0, -125.0], Some([225.0, -150.0])),
        ([250.0, -150.0], None),
        ([250.0, -175.0], Some([300.0, -175.0])),
        ([300.0, -225.0], None),
        ([350.0, -225.0], Some([350.0, -175.0])),
        ([400.0, -175.0], None),
        ([400.0, 175.0], None),
        ([350.0, 225.0], None),
        ([300.0, 225.0], Some([300.0, 175.0])),
        ([250.0, 175.0], None),
        ([250.0, 150.0], Some([225.0, 150.0])),
        ([225.0, 125.0], None),
    ]);
    o.extend(slot_notch(SLOT_AT[0]));
    o.extend(slot_notch(SLOT_AT[1]));
    o.extend([
        ([-225.0, 125.0], Some([-225.0, 150.0])),
        ([-250.0, 150.0], None),
        ([-250.0, 175.0], Some([-300.0, 175.0])),
        ([-300.0, 225.0], None),
        ([-350.0, 225.0], Some([-350.0, 175.0])),
    ]);
    o
}

fn four(p: [f64; 2]) -> [[f64; 2]; 4] {
    [
        [p[0], p[1]],
        [-p[0], p[1]],
        [-p[0], -p[1]],
        [p[0], -p[1]],
    ]
}

fn obround_tool(z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let [a, b] = OBROUND;
    let r = OBROUND_R;
    let ax_b = Ax2::new(Pnt::new(b, 0.0, z0), Dir::DZ, Dir::DX)?;
    let ax_a = Ax2::new(Pnt::new(a, 0.0, z0), Dir::DZ, Dir::DX)?;
    let cb: HCurve = Arc::new(Curve::Circle(Circle::new(ax_b, r)?));
    let ca: HCurve = Arc::new(Curve::Circle(Circle::new(ax_a, r)?));
    let edges = vec![
        MakeEdge::from_points(&Pnt::new(a, -r, z0), &Pnt::new(b, -r, z0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&cb, -FRAC_PI_2, FRAC_PI_2)?.edge()?.clone(),
        MakeEdge::from_points(&Pnt::new(b, r, z0), &Pnt::new(a, r, z0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&ca, FRAC_PI_2, 1.5 * PI)?.edge()?.clone(),
    ];
    prism_xy(&edges, z0, z1)
}

fn window_tool(z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let ([x0, y0], [x1, y1], r) = (WINDOW[0], WINDOW[1], WINDOW_R);
    let edges = walk_xy(
        &[
            ([x0 + r, y0], None),
            ([x1 - r, y0], Some([x1 - r, y0 + r])),
            ([x1, y0 + r], None),
            ([x1, y1 - r], Some([x1 - r, y1 - r])),
            ([x1 - r, y1], None),
            ([x0 + r, y1], Some([x0 + r, y1 - r])),
            ([x0, y1 - r], None),
            ([x0, y0 + r], Some([x0 + r, y0 + r])),
        ],
        z0,
    )?;
    prism_xy(&edges, z0, z1)
}

fn plate() -> Result<Shape, Refusal> {
    let mut part = prism_xy(&walk_xy(&outline(), UNDER)?, UNDER, TOP)?;
    for c in four(BOLT) {
        let h = cylinder(
            Ax2::from_pnt_dir(Pnt::new(c[0], c[1], UNDER - 2.0), Dir::DZ),
            BOLT_R,
            TOP - UNDER + 4.0,
        )?;
        part = cut(&part, &h)?;
    }
    part = cut(&part, &obround_tool(UNDER - 2.0, TOP + 2.0)?)?;
    part = cut(&part, &window_tool(UNDER - 2.0, TOP + 2.0)?)?;
    Ok(part)
}

fn lug_outline(sx: f64, sy: f64) -> Vec<Corner> {
    if sx > 0.0 && sy > 0.0 {
        return vec![
            ([250.0, 125.0], None),
            ([400.0, 125.0], None),
            ([400.0, 175.0], None),
            ([350.0, 225.0], None),
            ([300.0, 225.0], Some([300.0, 175.0])),
            ([250.0, 175.0], None),
        ];
    }
    let m = |p: [f64; 2]| [sx * p[0], sy * p[1]];
    if sx * sy > 0.0 {
        // (-1, -1): reflection preserves CCW orientation
        vec![
            (m([250.0, 125.0]), None),
            (m([400.0, 125.0]), None),
            (m([400.0, 175.0]), Some(m([350.0, 175.0]))),
            (m([350.0, 225.0]), None),
            (m([300.0, 225.0]), Some(m([300.0, 175.0]))),
            (m([250.0, 175.0]), None),
        ]
    } else {
        // (-1, 1) and (1, -1): reflection flips orientation, so reverse walk to stay CCW
        vec![
            (m([250.0, 125.0]), None),
            (m([250.0, 175.0]), Some(m([300.0, 175.0]))),
            (m([300.0, 225.0]), None),
            (m([350.0, 225.0]), Some(m([350.0, 175.0]))),
            (m([400.0, 175.0]), None),
            (m([400.0, 125.0]), None),
        ]
    }
}

/// Concave quarter-round prism swept from `p0` along `sweep_dir` by `length`.
/// `out` points from the corner along the horizontal wall face, `down` along the vertical wall.
fn concave_fillet_prism(
    p0: [f64; 3],
    out: [f64; 3],
    down: [f64; 3],
    r: f64,
    sweep_vec: [f64; 3],
) -> Result<Shape, Refusal> {
    let n = unit(cross(down, out));
    let a = add(p0, scale(out, r));
    let b = add(p0, scale(down, r));
    let c = add(a, scale(down, r));
    let x_dir = scale(down, -1.0);
    let ax2 = Ax2::new(pnt(c), dir(n)?, dir(x_dir)?)?;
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
    extrude(
        face.as_shape(),
        Vec3::new(sweep_vec[0], sweep_vec[1], sweep_vec[2]),
    )
}

fn lug(sx: f64, sy: f64, outline_prism: &Shape) -> Result<Shape, Refusal> {
    let body = prism_xy(&walk_xy(&lug_outline(sx, sy), FOOT)?, FOOT, UNDER)?;
    let p0 = [sx * 400.0, sy * 125.0, UNDER];
    let p1 = [sx * 250.0, sy * 125.0, UNDER];
    let d0 = [-sx, 0.0, 0.0];
    let d1 = [0.0, sy, 0.0];
    let bisector = unit(add(d0, d1));
    let over = 25.0;

    // Run 0 along y = sy*125 from x = sx*400 past x = sx*250, clipped at mitre plane
    let r0 = concave_fillet_prism(
        p0,
        [0.0, -sy, 0.0],
        [0.0, 0.0, -1.0],
        LUG_ROUND,
        scale(d0, 150.0 + over),
    )?;
    let r0 = keep_half(&r0, p1, scale(bisector, -1.0))?;

    // Run 1 along x = sx*250 from before y = sy*125 past y = sy*150, clipped at mitre plane
    let r1_start = add(p1, scale(d1, -over));
    let r1 = concave_fillet_prism(
        r1_start,
        [-sx, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        LUG_ROUND,
        scale(d1, 25.0 + 2.0 * over),
    )?;
    let r1 = keep_half(&r1, p1, bisector)?;

    let round = fuse(&r0, &r1)?;
    let round = common(&round, outline_prism)?;
    fuse(&body, &round)
}

/// Exact 14-face chamfered hexagonal prism embedded 2 mm into the plate (no booleans).
fn hex_boss_body() -> Result<Shape, Refusal> {
    let r_hex = HEX_FLATS / 3.0_f64.sqrt();
    let yc = HEX_CORNER - r_hex;
    let r_top = (HEX_FLATS - 2.0 * HEX_CHAMFER) / 3.0_f64.sqrt();
    let h = HEX_HEIGHT;
    let ch = HEX_CHAMFER;
    let z_embed = TOP - 2.0;

    let mut embed = [[0.0; 3]; 6];
    let mut mid = [[0.0; 3]; 6];
    let mut top = [[0.0; 3]; 6];
    for k in 0..6 {
        let a = FRAC_PI_2 + (k as f64) * PI / 3.0;
        let (s, c) = a.sin_cos();
        embed[k] = [r_hex * c, yc + r_hex * s, z_embed];
        mid[k] = [r_hex * c, yc + r_hex * s, TOP + h - ch];
        top[k] = [r_top * c, yc + r_top * s, TOP + h];
    }

    let mut sewing = Sewing::new(1e-5, true, true, true, false);
    let mut bot_pts: Vec<Pnt> = embed.iter().map(|&p| pnt(p)).collect();
    bot_pts.reverse();
    sewing.add(polygon_face(&bot_pts)?.as_shape())?;
    let top_pts: Vec<Pnt> = top.iter().map(|&p| pnt(p)).collect();
    sewing.add(polygon_face(&top_pts)?.as_shape())?;
    for k in 0..6 {
        let kn = (k + 1) % 6;
        sewing.add(
            polygon_face(&[pnt(embed[k]), pnt(embed[kn]), pnt(mid[kn]), pnt(mid[k])])?.as_shape(),
        )?;
        sewing.add(
            polygon_face(&[pnt(mid[k]), pnt(mid[kn]), pnt(top[kn]), pnt(top[k])])?.as_shape(),
        )?;
    }
    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal("boss: sewing produced no shell".into()));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn side_drill_parts(x: f64) -> Result<(Shape, Shape), Refusal> {
    let (start, full) = (FRONT - 5.0, FRONT + DRILL_DEPTH);
    let cone_h = DRILL_R / (DRILL_POINT / 2.0).tan();
    let cyl = cylinder(
        Ax2::from_pnt_dir(Pnt::new(x, start, DRILL_Z), Dir::DY),
        DRILL_R,
        full - start,
    )?;
    let tip = cone(
        Ax2::from_pnt_dir(Pnt::new(x, full, DRILL_Z), Dir::DY),
        DRILL_R,
        0.0,
        cone_h,
    )?;
    Ok((cyl, tip))
}

/// Add hexagonal boss (z = 0..50, 5×5 top chamfer, R5 mitred foot round) by fusing a flat-sided
/// stepped hexagon (apothem 55 for z = -2..5, apothem 50 for z = 5..45, chamfer 45..50) and then
/// cutting 6 cylinders along the 6 flats to carve the exact mitred R5 concave foot round.
fn add_boss_mitred(mut part: Shape) -> Result<Shape, Refusal> {
    let r_hex = HEX_FLATS / 3.0_f64.sqrt();
    let r_foot = (HEX_FLATS + 2.0 * HEX_ROUND) / 3.0_f64.sqrt();
    let yc = HEX_CORNER - r_hex;
    let z_embed = TOP - 2.0;

    let hex_pts = |rad: f64, z: f64| -> [Pnt; 6] {
        let mut pts = [Pnt::new(0.0, 0.0, 0.0); 6];
        for k in 0..6 {
            let a = FRAC_PI_2 + (k as f64) * PI / 3.0;
            pts[k] = Pnt::new(rad * a.cos(), yc + rad * a.sin(), z);
        }
        pts
    };

    // 1. Foot pedestal hexagon (apothem 55, z = -2..5)
    let foot_bot = hex_pts(r_foot, z_embed);
    let foot_edges: Vec<Edge> = (0..6)
        .map(|k| {
            Ok(MakeEdge::from_points(&foot_bot[k], &foot_bot[(k + 1) % 6])?
                .edge()?
                .clone())
        })
        .collect::<Result<_, Refusal>>()?;
    let pedestal = prism_xy(&foot_edges, z_embed, TOP + HEX_ROUND)?;
    part = fuse(&part, &pedestal)?;

    // 2. Upper chamfered hexagon body (apothem 50, z = 0..50 with 5×5 chamfer at 45..50)
    let hex_body = hex_boss_body()?;
    part = fuse(&part, &hex_body)?;

    // 3. Cut 6 cylinders of radius HEX_ROUND along the 6 flats, centered at (u = 50 + R, z = R)
    let eps = 2e-4;
    let base = hex_pts(r_hex, TOP);
    for k in 0..6 {
        let kn = (k + 1) % 6;
        let dx = base[kn].x() - base[k].x();
        let dy = base[kn].y() - base[k].y();
        let len = dx.hypot(dy);
        let d = [dx / len, dy / len];
        let out = [d[1], -d[0]];
        let over = 20.0;
        let cx = base[k].x() - over * d[0] + (HEX_ROUND + eps) * out[0];
        let cy = base[k].y() - over * d[1] + (HEX_ROUND + eps) * out[1];
        let cz = TOP + HEX_ROUND + eps;
        let cyl = cylinder(
            Ax2::from_pnt_dir(Pnt::new(cx, cy, cz), Dir::new(d[0], d[1], 0.0)?),
            HEX_ROUND,
            len + 2.0 * over,
        )?;
        part = cut(&part, &cyl)?;
    }
    Ok(part)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut part = plate()?;
    let outline_prism = prism_xy(
        &walk_xy(&outline(), UNDER - 2.0 * LUG_ROUND)?,
        UNDER - 2.0 * LUG_ROUND,
        UNDER + LUG_ROUND,
    )?;
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let l = lug(sx, sy, &outline_prism)?;
        part = fuse(&part, &l)?;
    }
    part = add_boss_mitred(part)?;

    for c in four(LUG_HOLE) {
        let h = cylinder(
            Ax2::from_pnt_dir(Pnt::new(c[0], c[1], FOOT - 1.0), Dir::DZ),
            LUG_HOLE_R,
            TOP - FOOT + 2.0,
        )?;
        part = cut(&part, &h)?;
    }
    for x in DRILL_X {
        let (cyl, tip) = side_drill_parts(x)?;
        part = cut(&part, &cyl)?;
        part = cut(&part, &tip)?;
    }
    Ok(part)
}
