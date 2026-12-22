use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepbuilder2::find_surface::make_face_wire;
use occt_geom::{BezierCurve, BezierSurface, Curve, HCurve, HSurface, Surface};
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, Shell};
use std::sync::Arc;

type Pt = (f64, f64, f64);
type Row = [Pt; 4];
type Net = [Row; 4];

const RIM: [(f64, f64); 4] = [(1.4, 2.4), (1.3375, 2.53125), (1.4375, 2.53125), (1.5, 2.4)];
const UPPER_BODY: [(f64, f64); 4] = [(1.5, 2.4), (1.75, 1.875), (2.0, 1.35), (2.0, 0.9)];
const LOWER_BODY: [(f64, f64); 4] = [(2.0, 0.9), (2.0, 0.45), (1.5, 0.225), (1.5, 0.15)];
const BOTTOM: [(f64, f64); 4] = [(1.5, 0.15), (1.5, 0.075), (1.425, 0.0), (0.0, 0.0)];
const KNOB: [(f64, f64); 4] = [(0.0, 3.15), (0.8, 3.15), (0.0, 2.85), (0.2, 2.7)];
const LID: [(f64, f64); 4] = [(0.2, 2.7), (0.4, 2.55), (1.3, 2.55), (1.3, 2.4)];

const HANDLE: [Net; 2] = [
    [
        [(-1.6, 0.0, 2.025), (-1.6, -0.3, 2.025), (-1.5, -0.3, 2.25), (-1.5, 0.0, 2.25)],
        [(-2.3, 0.0, 2.025), (-2.3, -0.3, 2.025), (-2.5, -0.3, 2.25), (-2.5, 0.0, 2.25)],
        [(-2.7, 0.0, 2.025), (-2.7, -0.3, 2.025), (-3.0, -0.3, 2.25), (-3.0, 0.0, 2.25)],
        [(-2.7, 0.0, 1.8), (-2.7, -0.3, 1.8), (-3.0, -0.3, 1.8), (-3.0, 0.0, 1.8)],
    ],
    [
        [(-2.7, 0.0, 1.8), (-2.7, -0.3, 1.8), (-3.0, -0.3, 1.8), (-3.0, 0.0, 1.8)],
        [(-2.7, 0.0, 1.575), (-2.7, -0.3, 1.575), (-3.0, -0.3, 1.35), (-3.0, 0.0, 1.35)],
        [(-2.5, 0.0, 1.125), (-2.5, -0.3, 1.125), (-2.65, -0.3, 0.9375), (-2.65, 0.0, 0.9375)],
        [(-2.0, 0.0, 0.9), (-2.0, -0.3, 0.9), (-1.9, -0.3, 0.6), (-1.9, 0.0, 0.6)],
    ],
];

const SPOUT: [Net; 2] = [
    [
        [(1.7, 0.0, 1.425), (1.7, -0.66, 1.425), (1.7, -0.66, 0.6), (1.7, 0.0, 0.6)],
        [(2.6, 0.0, 1.425), (2.6, -0.66, 1.425), (3.1, -0.66, 0.825), (3.1, 0.0, 0.825)],
        [(2.3, 0.0, 2.1), (2.3, -0.25, 2.1), (2.4, -0.25, 2.025), (2.4, 0.0, 2.025)],
        [(2.7, 0.0, 2.4), (2.7, -0.25, 2.4), (3.3, -0.25, 2.4), (3.3, 0.0, 2.4)],
    ],
    [
        [(2.7, 0.0, 2.4), (2.7, -0.25, 2.4), (3.3, -0.25, 2.4), (3.3, 0.0, 2.4)],
        [(2.8, 0.0, 2.475), (2.8, -0.25, 2.475), (3.525, -0.25, 2.49375), (3.525, 0.0, 2.49375)],
        [(2.9, 0.0, 2.475), (2.9, -0.15, 2.475), (3.45, -0.15, 2.5125), (3.45, 0.0, 2.5125)],
        [(2.8, 0.0, 2.4), (2.8, -0.15, 2.4), (3.2, -0.15, 2.4), (3.2, 0.0, 2.4)],
    ],
];

fn quarter_turn(p: Pt, quarters: usize) -> Pt {
    let (mut x, mut y, z) = p;
    for _ in 0..quarters {
        let nx = y;
        let ny = -x;
        x = nx;
        y = ny;
    }
    (x, y, z)
}

fn ring(profile: &[(f64, f64); 4], knob: bool) -> [Net; 4] {
    let mut base: Net = [[(0.0, 0.0, 0.0); 4]; 4];
    for (i, &(r, z)) in profile.iter().enumerate() {
        let k = if knob && i == 1 { 0.5625 } else { 0.56 };
        base[i] = [(r, 0.0, z), (r, -k * r, z), (k * r, -r, z), (0.0, -r, z)];
    }
    let mut out: [Net; 4] = [[[(0.0, 0.0, 0.0); 4]; 4]; 4];
    for q in 0..4 {
        for i in 0..4 {
            for j in 0..4 {
                out[q][i][j] = quarter_turn(base[i][j], q);
            }
        }
    }
    out
}

fn mirrored(net: &Net) -> Net {
    let mut out = [[(0.0, 0.0, 0.0); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let (x, y, z) = net[i][3 - j];
            out[i][j] = (x, -y, z);
        }
    }
    out
}

fn patch(net: &Net) -> Result<Face, Refusal> {
    let mut poles = Vec::with_capacity(16);
    for row in net {
        for &(x, y, z) in row {
            poles.push(Pnt::new(x, y, z));
        }
    }
    let surf: HSurface = Arc::new(Surface::Bezier(BezierSurface::new(&poles, 4)?));
    Ok(MakeFace::surface(&surf, 1e-9)?.face_result()?.clone())
}

fn cap(rows: &[Row]) -> Result<Face, Refusal> {
    let mut edges = Vec::with_capacity(rows.len());
    for row in rows {
        let pts: Vec<Pnt> = row.iter().map(|&(x, y, z)| Pnt::new(x, y, z)).collect();
        let c: HCurve = Arc::new(Curve::Bezier(BezierCurve::new(pts)?));
        edges.push(MakeEdge::curve(&c)?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let (_, face_opt) = make_face_wire(&wire, true)?;
    face_opt.ok_or_else(|| Refusal("make_face_wire found no plane through a cap's loop".into()))
}

fn solid(nets: &[Net], caps: &[Vec<Row>], what: &str) -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    for net in nets {
        sewing.add(patch(net)?.as_shape())?;
    }
    for rows in caps {
        sewing.add(cap(rows)?.as_shape())?;
    }
    sewing.perform()?;

    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal(format!("Sewing made no shell of the {what}'s faces")));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut made = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut made)?;
    Ok(made.into_shape())
}

fn halves(nets: &[Net; 2]) -> Vec<Net> {
    vec![nets[0], nets[1], mirrored(&nets[0]), mirrored(&nets[1])]
}

pub fn build() -> Result<Shape, Refusal> {
    let rim = ring(&RIM, false);
    let upper = ring(&UPPER_BODY, false);
    let lower = ring(&LOWER_BODY, false);
    let bottom = ring(&BOTTOM, false);
    let knob = ring(&KNOB, true);
    let lid_ring = ring(&LID, false);

    let mut body_nets = Vec::with_capacity(16);
    body_nets.extend_from_slice(&rim);
    body_nets.extend_from_slice(&upper);
    body_nets.extend_from_slice(&lower);
    body_nets.extend_from_slice(&bottom);
    let body = solid(
        &body_nets,
        &[rim.iter().map(|n| n[0]).collect()],
        "body",
    )?;

    let mut lid_nets = Vec::with_capacity(8);
    lid_nets.extend_from_slice(&knob);
    lid_nets.extend_from_slice(&lid_ring);
    let lid = solid(
        &lid_nets,
        &[lid_ring.iter().map(|n| n[3]).collect()],
        "lid",
    )?;

    let spout = solid(
        &halves(&SPOUT),
        &[
            vec![SPOUT[0][0], mirrored(&SPOUT[0])[0]],
            vec![SPOUT[1][3], mirrored(&SPOUT[1])[3]],
        ],
        "spout",
    )?;

    let handle = solid(
        &halves(&HANDLE),
        &[
            vec![HANDLE[0][0], mirrored(&HANDLE[0])[0]],
            vec![HANDLE[1][3], mirrored(&HANDLE[1])[3]],
        ],
        "handle",
    )?;

    let mut teapot = body;
    for part in [&lid, &spout, &handle] {
        teapot = fuse(&teapot, part)?;
    }
    Ok(teapot)
}
