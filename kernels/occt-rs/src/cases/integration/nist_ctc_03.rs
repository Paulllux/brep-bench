//! NIST CTC-03 sheet-metal bracket, built piece-by-piece in millimetres.
//!
//! Sheet thickness T = 1.90754 mm (0.0751 in), inside bend radius R = 6.35 mm (1/4 in),
//! outside radius RO = 8.25754 mm: relieved web with holes and slots, front/back walls and
//! notched/chamfered/drilled flanges, left/right short walls, and a 45° drilled tab.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::{Edge, Shape};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const T: f64 = 1.90754;
const R: f64 = 6.35;
const RO: f64 = R + T;

const X_LEFT: f64 = -241.3;
const X_RIGHT: f64 = 0.0;
const WEB: f64 = 76.2;
const RELIEF_LEFT: f64 = -232.41;
const RELIEF_RIGHT: f64 = -8.89;

const SIDE_FRONT: f64 = 59.98972;
const SIDE_BACK: f64 = 425.45508;
const FRONT_BEND: f64 = 58.08726;
const BACK_BEND: f64 = 426.38726;
const LONG_BEND: f64 = 69.85;
const FRONT_FOOT: f64 = 43.47972;
const BACK_FOOT: f64 = 440.9948;
const RELIEF_FLOOR: f64 = 57.27954;
const FRONT_EDGE: f64 = 0.0;
const BACK_EDGE: f64 = 485.4448;

const SIDE_BEND: f64 = WEB + T + R;

const TAB_BEND: [f64; 2] = [14.60754, 113.56594];
const TAB_FROM: f64 = 181.12486;
const TAB_TO: f64 = 308.12486;
const TAB_LENGTH: f64 = 2.41 * 25.4;
const TAB_ROUND: f64 = 12.7;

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

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn dir(d: [f64; 3]) -> Result<Dir, Refusal> {
    Ok(Dir::new(d[0], d[1], d[2])?)
}

/// 2D sketch plane `o + a*u + b*v`, normal `u × v`.
#[derive(Clone, Copy)]
struct SketchPlane {
    o: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
}

impl SketchPlane {
    fn yz() -> Self {
        Self {
            o: [0.0; 3],
            u: [0.0, 1.0, 0.0],
            v: [0.0, 0.0, 1.0],
        }
    }

    fn xz() -> Self {
        Self {
            o: [0.0; 3],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
        }
    }

    fn xy() -> Self {
        Self {
            o: [0.0; 3],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        }
    }

    fn normal(&self) -> [f64; 3] {
        cross(self.u, self.v)
    }

    fn shifted(&self, delta: [f64; 3]) -> Self {
        Self {
            o: add(self.o, delta),
            u: self.u,
            v: self.v,
        }
    }

    fn at(&self, p: [f64; 2]) -> Pnt {
        pnt(add(self.o, add(scale(self.u, p[0]), scale(self.v, p[1]))))
    }

    fn on(c: [f64; 2], r: f64, deg: f64) -> [f64; 2] {
        let a = deg.to_radians();
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }

    fn line(&self, a: [f64; 2], b: [f64; 2]) -> Result<Edge, Refusal> {
        Ok(MakeEdge::from_points(&self.at(a), &self.at(b))?.edge()?.clone())
    }

    fn arc(&self, c: [f64; 2], r: f64, from_deg: f64, to_deg: f64) -> Result<Edge, Refusal> {
        let ax2 = Ax2::new(self.at(c), dir(self.normal())?, dir(self.u)?)?;
        let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
        let (a0, a1) = (from_deg.to_radians(), to_deg.to_radians());
        if a1 >= a0 {
            Ok(MakeEdge::curve_params(&circ, a0, a1)?.edge()?.clone())
        } else {
            Ok(MakeEdge::curve_params(&circ, a1, a0)?
                .edge()?
                .clone()
                .reversed())
        }
    }

    fn polygon(&self, pts: &[[f64; 2]]) -> Result<Vec<Edge>, Refusal> {
        let mut edges = Vec::with_capacity(pts.len());
        for k in 0..pts.len() {
            edges.push(self.line(pts[k], pts[(k + 1) % pts.len()])?);
        }
        Ok(edges)
    }

    fn bend(&self, c: [f64; 2], from_deg: f64, to_deg: f64) -> Result<Vec<Edge>, Refusal> {
        Ok(vec![
            self.arc(c, R, from_deg, to_deg)?,
            self.line(Self::on(c, R, to_deg), Self::on(c, RO, to_deg))?,
            self.arc(c, RO, to_deg, from_deg)?,
            self.line(Self::on(c, RO, from_deg), Self::on(c, R, from_deg))?,
        ])
    }

    fn prism(&self, edges: &[Edge], delta: [f64; 3]) -> Result<Shape, Refusal> {
        let wire = MakeWire::from_edges(edges)?.wire()?.clone();
        let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
            pnt(self.o),
            dir(self.normal())?,
            dir(self.u)?,
        )?)));
        let face = MakeFace::surface_wire(&pl, &wire, true)?
            .face_result()?
            .clone();
        extrude(face.as_shape(), Vec3::new(delta[0], delta[1], delta[2]))
    }

    /// Extrude a 2D region along the plane's principal coordinate axis from `lo` to `hi`.
    fn slab_with<F>(&self, lo: f64, hi: f64, make_edges: F) -> Result<Shape, Refusal>
    where
        F: FnOnce(&SketchPlane) -> Result<Vec<Edge>, Refusal>,
    {
        let n = self.normal();
        let k = (0..3)
            .max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs()))
            .unwrap_or(0);
        let mut shift = [0.0; 3];
        shift[k] = lo;
        let mut ext = [0.0; 3];
        ext[k] = hi - lo;
        let p = self.shifted(shift);
        let edges = make_edges(&p)?;
        p.prism(&edges, ext)
    }
}

fn hole_z(x: f64, y: f64, r: f64, z0: f64, z1: f64) -> Result<Shape, Refusal> {
    cylinder(
        Ax2::from_pnt_dir(Pnt::new(x, y, z0), Dir::DZ),
        r,
        z1 - z0,
    )
}

fn slot_z(x: f64, y0: f64, y1: f64, r: f64, z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let p = SketchPlane::xy().shifted([0.0, 0.0, z0]);
    let edges = vec![
        p.arc([x, y0], r, 180.0, 360.0)?,
        p.line([x + r, y0], [x + r, y1])?,
        p.arc([x, y1], r, 0.0, 180.0)?,
        p.line([x - r, y1], [x - r, y0])?,
    ];
    p.prism(&edges, [0.0, 0.0, z1 - z0])
}

fn web() -> Result<Shape, Refusal> {
    let mut part = SketchPlane::xy().slab_with(WEB, WEB + T, |p| {
        p.polygon(&[
            [X_LEFT, SIDE_FRONT],
            [RELIEF_LEFT, SIDE_FRONT],
            [RELIEF_LEFT, FRONT_BEND],
            [RELIEF_RIGHT, FRONT_BEND],
            [RELIEF_RIGHT, SIDE_FRONT],
            [X_RIGHT, SIDE_FRONT],
            [X_RIGHT, SIDE_BACK],
            [RELIEF_RIGHT, SIDE_BACK],
            [RELIEF_RIGHT, BACK_BEND],
            [RELIEF_LEFT, BACK_BEND],
            [RELIEF_LEFT, SIDE_BACK],
            [X_LEFT, SIDE_BACK],
        ])
    })?;
    let (z0, z1) = (WEB - 2.0, WEB + T + 2.0);
    for y in [96.774, 141.224, 185.674, 230.124] {
        part = cut(&part, &hole_z(-38.1, y, 7.9375, z0, z1)?)?;
    }
    part = cut(&part, &hole_z(-63.0174, 331.5208, 19.05, z0, z1)?)?;
    part = cut(&part, &hole_z(-151.9174, 356.9208, 25.4, z0, z1)?)?;
    for x in [-126.5174, -190.0174] {
        part = cut(&part, &slot_z(x, 122.0724, 210.9724, 9.525, z0, z1)?)?;
    }
    Ok(part)
}

fn front_flange() -> Result<Shape, Refusal> {
    let (y0, y1) = (FRONT_EDGE, FRONT_FOOT);
    let (notch, deep) = (25.4, 31.75);
    let mut flat = SketchPlane::xy().slab_with(0.0, T, |p| {
        Ok(vec![
            p.line([X_LEFT, y1], [X_LEFT, y0 + 12.7])?,
            p.line([X_LEFT, y0 + 12.7], [-228.6, y0])?,
            p.line([-228.6, y0], [-184.15, y0])?,
            p.line([-184.15, y0], [-184.15, notch])?,
            p.arc([-177.8, notch], 6.35, 180.0, 90.0)?,
            p.line([-177.8, deep], [-63.5, deep])?,
            p.arc([-63.5, notch], 6.35, 90.0, 0.0)?,
            p.line([-57.15, notch], [-57.15, y0])?,
            p.line([-57.15, y0], [-12.7, y0])?,
            p.line([-12.7, y0], [X_RIGHT, y0 + 12.7])?,
            p.line([X_RIGHT, y0 + 12.7], [X_RIGHT, y1])?,
            p.line([X_RIGHT, y1], [X_LEFT, y1])?,
        ])
    })?;
    for x in [-222.25, -19.05] {
        flat = cut(&flat, &hole_z(x, 19.05, 5.5626, -2.0, T + 2.0)?)?;
    }
    Ok(flat)
}

fn back_flange() -> Result<Shape, Refusal> {
    let (y0, y1) = (BACK_FOOT, BACK_EDGE);
    let (mouth, deep) = (479.0948, 453.6948);
    let floor = deep + 6.35;
    let mut flat = SketchPlane::xy().slab_with(0.0, T, |p| {
        Ok(vec![
            p.line([X_LEFT, y0], [X_RIGHT, y0])?,
            p.line([X_RIGHT, y0], [X_RIGHT, y1 - 12.7])?,
            p.line([X_RIGHT, y1 - 12.7], [-12.7, y1])?,
            p.line([-12.7, y1], [-50.8, y1])?,
            p.arc([-50.8, mouth], 6.35, 90.0, 180.0)?,
            p.line([-57.15, mouth], [-57.15, floor])?,
            p.arc([-63.5, floor], 6.35, 360.0, 270.0)?,
            p.line([-63.5, deep], [-177.8, deep])?,
            p.arc([-177.8, floor], 6.35, 270.0, 180.0)?,
            p.line([-184.15, floor], [-184.15, mouth])?,
            p.arc([-190.5, mouth], 6.35, 0.0, 90.0)?,
            p.line([-190.5, y1], [-228.6, y1])?,
            p.line([-228.6, y1], [X_LEFT, y1 - 12.7])?,
            p.line([X_LEFT, y1 - 12.7], [X_LEFT, y0])?,
        ])
    })?;
    for x in [-222.25, -19.05] {
        flat = cut(&flat, &hole_z(x, 466.3948, 5.5626, -2.0, T + 2.0)?)?;
    }
    Ok(flat)
}

fn long_side(
    bend: f64,
    wall: f64,
    foot: f64,
    flat: Shape,
    back: bool,
) -> Result<Shape, Refusal> {
    let (web_end, wall_top) = if back { (0.0, 90.0) } else { (90.0, 180.0) };
    let upper = SketchPlane::yz().slab_with(RELIEF_LEFT, RELIEF_RIGHT, |p| {
        p.bend([bend, LONG_BEND], web_end, wall_top)
    })?;
    let standing = SketchPlane::xz().slab_with(wall, wall + T, |p| {
        p.polygon(&[
            [X_LEFT, RO],
            [X_RIGHT, RO],
            [X_RIGHT, RELIEF_FLOOR],
            [RELIEF_RIGHT, RELIEF_FLOOR],
            [RELIEF_RIGHT, LONG_BEND],
            [RELIEF_LEFT, LONG_BEND],
            [RELIEF_LEFT, RELIEF_FLOOR],
            [X_LEFT, RELIEF_FLOOR],
        ])
    })?;
    let (wall_foot, flange_end) = if back { (180.0, 270.0) } else { (270.0, 360.0) };
    let lower = SketchPlane::yz().slab_with(X_LEFT, X_RIGHT, |p| {
        p.bend([foot, RO], wall_foot, flange_end)
    })?;
    let mut b = fuse(&upper, &standing)?;
    b = fuse(&b, &lower)?;
    fuse(&b, &flat)
}

fn tab_plate() -> Result<Shape, Refusal> {
    let s = FRAC_1_SQRT_2;
    let start = SketchPlane::on(TAB_BEND, R, 135.0);
    let p = SketchPlane {
        o: [start[0], 0.0, start[1]],
        u: [0.0, 1.0, 0.0],
        v: [s, 0.0, s],
    };
    let n = p.normal();
    let (a, b, l, r) = (TAB_FROM, TAB_TO, TAB_LENGTH, TAB_ROUND);
    let edges = vec![
        p.line([a, 0.0], [b, 0.0])?,
        p.line([b, 0.0], [b, l - r])?,
        p.arc([b - r, l - r], r, 0.0, 90.0)?,
        p.line([b - r, l], [a + r, l])?,
        p.arc([a + r, l - r], r, 90.0, 180.0)?,
        p.line([a, l - r], [a, 0.0])?,
    ];
    let mut tab = p.prism(&edges, scale(n, -T))?;
    let drill_tab = |uv: [f64; 2], rad: f64| -> Result<Shape, Refusal> {
        let pt = add(p.o, add(scale(p.u, uv[0]), scale(p.v, uv[1])));
        let from = add(pt, scale(n, -T - 3.0));
        cylinder(Ax2::from_pnt_dir(pnt(from), dir(n)?), rad, T + 6.0)
    };
    tab = cut(&tab, &drill_tab([244.62486, 1.21 * 25.4], 13.5255)?)?;
    for y in [225.57486, 263.67486] {
        for out in [0.66, 1.91] {
            tab = cut(&tab, &drill_tab([y, out * 25.4], 2.38125)?)?;
        }
    }
    Ok(tab)
}

fn right_side() -> Result<Shape, Refusal> {
    let bend = SketchPlane::xz().slab_with(SIDE_FRONT, SIDE_BACK, |p| {
        p.bend([X_RIGHT, SIDE_BEND], 270.0, 360.0)
    })?;
    let (top, step, tab) = (116.20754, 100.96754, TAB_BEND[1]);
    let (c0, c1) = ([SIDE_FRONT + 12.7, top - 12.7], [SIDE_BACK - 12.7, top - 12.7]);
    let wall = SketchPlane::yz().slab_with(X_RIGHT + R, X_RIGHT + RO, |p| {
        Ok(vec![
            p.line([SIDE_FRONT, SIDE_BEND], [SIDE_BACK, SIDE_BEND])?,
            p.line([SIDE_BACK, SIDE_BEND], [SIDE_BACK, c1[1]])?,
            p.arc(c1, 12.7, 0.0, 90.0)?,
            p.line([c1[0], top], [386.86486, top])?,
            p.line([386.86486, top], [371.62486, step])?,
            p.line([371.62486, step], [TAB_TO, step])?,
            p.line([TAB_TO, step], [TAB_TO, tab])?,
            p.line([TAB_TO, tab], [TAB_FROM, tab])?,
            p.line([TAB_FROM, tab], [TAB_FROM, step])?,
            p.line([TAB_FROM, step], [117.62486, step])?,
            p.line([117.62486, step], [102.38486, top])?,
            p.line([102.38486, top], [c0[0], top])?,
            p.arc(c0, 12.7, 90.0, 180.0)?,
            p.line([SIDE_FRONT, c0[1]], [SIDE_FRONT, SIDE_BEND])?,
        ])
    })?;
    let tab_bend = SketchPlane::xz().slab_with(TAB_FROM, TAB_TO, |p| {
        p.bend(TAB_BEND, 135.0, 180.0)
    })?;
    let mut b = fuse(&bend, &wall)?;
    b = fuse(&b, &tab_bend)?;
    fuse(&b, &tab_plate()?)
}

fn left_side() -> Result<Shape, Refusal> {
    let bend = SketchPlane::xz().slab_with(SIDE_FRONT, SIDE_BACK, |p| {
        p.bend([X_LEFT, SIDE_BEND], 180.0, 270.0)
    })?;
    let (top, chamfer) = (128.90754, 25.4);
    let wall = SketchPlane::yz().slab_with(X_LEFT - RO, X_LEFT - R, |p| {
        p.polygon(&[
            [SIDE_FRONT, SIDE_BEND],
            [SIDE_BACK, SIDE_BEND],
            [SIDE_BACK, top - chamfer],
            [SIDE_BACK - chamfer, top],
            [SIDE_FRONT + chamfer, top],
            [SIDE_FRONT, top - chamfer],
        ])
    })?;
    fuse(&bend, &wall)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut b = web()?;
    let front = long_side(FRONT_BEND, FRONT_BEND - R - T, FRONT_FOOT, front_flange()?, false)?;
    b = fuse(&b, &front)?;
    let back = long_side(BACK_BEND, BACK_BEND + R, BACK_FOOT, back_flange()?, true)?;
    b = fuse(&b, &back)?;
    b = fuse(&b, &right_side()?)?;
    b = fuse(&b, &left_side()?)?;
    Ok(b)
}
