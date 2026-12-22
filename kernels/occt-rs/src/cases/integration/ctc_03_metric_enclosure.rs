//! Metric CTC-03 sheet-metal enclosure (Aetheris metric re-authoring of NIST CTC-03).
//!
//! 2 mm stock, 6 mm inside bend radii (8 mm outside), 240 x 370 mm deck, opposed mounting
//! flanges with chamfers, notches, and mounting holes, bend reliefs, 45° service tab, and 17
//! openings.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::{Edge, Shape};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const T: f64 = 2.0;
const INSIDE: f64 = 6.0;
const OUTSIDE: f64 = INSIDE + T;
const DECK: f64 = 76.2;
const FLOOR: f64 = 0.2;
const LEFT: f64 = -241.3;
const RIGHT: f64 = -1.3;

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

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

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn dir(d: [f64; 3]) -> Result<Dir, Refusal> {
    Ok(Dir::new(d[0], d[1], d[2])?)
}

/// 2D profile pen in a plane `o + a*u + b*v` with normal `u × v`.
struct Pen {
    o: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    start: [f64; 2],
    at: [f64; 2],
    heading: f64,
    edges: Vec<Edge>,
}

impl Pen {
    fn new(o: [f64; 3], u: [f64; 3], v: [f64; 3], start: [f64; 2]) -> Self {
        Self {
            o,
            u,
            v,
            start,
            at: start,
            heading: 0.0,
            edges: Vec::new(),
        }
    }

    fn normal(&self) -> [f64; 3] {
        unit(cross(self.u, self.v))
    }

    fn point(&self, p: [f64; 2]) -> Pnt {
        pnt(add(self.o, add(scale(self.u, p[0]), scale(self.v, p[1]))))
    }

    fn to(mut self, q: [f64; 2]) -> Result<Self, Refusal> {
        let (dx, dy) = (q[0] - self.at[0], q[1] - self.at[1]);
        if dx.hypot(dy) > 1e-12 {
            let e = MakeEdge::from_points(&self.point(self.at), &self.point(q))?
                .edge()?
                .clone();
            self.edges.push(e);
            self.heading = dy.atan2(dx);
        }
        self.at = q;
        Ok(self)
    }

    fn head(mut self, deg: f64) -> Self {
        self.heading = deg.to_radians();
        self
    }

    fn arc(mut self, radius: f64, deg: f64) -> Result<Self, Refusal> {
        let (r, side) = (radius.abs(), radius.signum());
        let (s, c) = self.heading.sin_cos();
        let centre = [self.at[0] - side * r * s, self.at[1] + side * r * c];
        let a0 = (self.at[1] - centre[1]).atan2(self.at[0] - centre[0]);
        let sweep = deg.to_radians();
        let a1 = a0 + side * sweep;
        let ax2 = Ax2::new(self.point(centre), dir(self.normal())?, dir(self.u)?)?;
        let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
        let edge = if side > 0.0 {
            MakeEdge::curve_params(&circ, a0, a1)?.edge()?.clone()
        } else {
            MakeEdge::curve_params(&circ, a1, a0)?
                .edge()?
                .clone()
                .reversed()
        };
        self.edges.push(edge);
        self.at = [centre[0] + r * a1.cos(), centre[1] + r * a1.sin()];
        self.heading += side * sweep;
        Ok(self)
    }

    fn arc_to(self, to: [f64; 2], radius: f64, anticlockwise: bool) -> Result<Self, Refusal> {
        let from = self.at;
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let chord = dx.hypot(dy);
        let inward = (radius * radius - chord * chord / 4.0).sqrt() / chord;
        let side = if anticlockwise { 1.0 } else { -1.0 };
        let centre = [
            from[0] + dx / 2.0 - side * inward * dy,
            from[1] + dy / 2.0 + side * inward * dx,
        ];
        let a = (from[1] - centre[1]).atan2(from[0] - centre[0]);
        let b = (to[1] - centre[1]).atan2(to[0] - centre[0]);
        let mut sweep = (b - a).to_degrees() * side;
        if sweep < 0.0 {
            sweep += 360.0;
        }
        let mut pen = self
            .head(a.to_degrees() + side * 90.0)
            .arc(side * radius, sweep)?;
        pen.at = to;
        Ok(pen)
    }

    fn prism(self, depth: f64) -> Result<Shape, Refusal> {
        let start = self.start;
        let pen = self.to(start)?;
        let n = pen.normal();
        let wire = MakeWire::from_edges(&pen.edges)?.wire()?.clone();
        let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
            pnt(pen.o),
            dir(n)?,
            dir(pen.u)?,
        )?)));
        let face = MakeFace::surface_wire(&pl, &wire, true)?
            .face_result()?
            .clone();
        extrude(face.as_shape(), Vec3::new(n[0] * depth, n[1] * depth, n[2] * depth))
    }
}

fn drill(centre: [f64; 3], axis: [f64; 3], radius: f64, reach: f64) -> Result<Shape, Refusal> {
    let from = add(centre, scale(axis, -reach));
    cylinder(Ax2::from_pnt_dir(pnt(from), dir(axis)?), radius, 2.0 * reach)
}

fn slot(x: f64, y0: f64, y1: f64, radius: f64, z0: f64, z1: f64) -> Result<Shape, Refusal> {
    Pen::new([0.0, 0.0, z0], X, Y, [x + radius, y0])
        .to([x + radius, y1])?
        .arc(radius, 180.0)?
        .to([x - radius, y0])?
        .arc(radius, 180.0)?
        .prism(z1 - z0)
}

fn channel() -> Result<Shape, Refusal> {
    let (front_foot, front_top) = (44.08726, 58.08726);
    let (back_top, back_foot) = (428.08726, 442.08726);
    let (foot, top) = (FLOOR + T + INSIDE, DECK - INSIDE);
    Pen::new([LEFT, 0.0, 0.0], Y, Z, [0.08726, FLOOR])
        .to([front_foot, FLOOR])?
        .arc(OUTSIDE, 90.0)?
        .to([front_foot + OUTSIDE, top])?
        .arc(-INSIDE, 90.0)?
        .to([back_top, DECK])?
        .arc(-INSIDE, 90.0)?
        .to([back_top + INSIDE, foot])?
        .arc(OUTSIDE, 90.0)?
        .to([486.08726, FLOOR])?
        .to([486.08726, FLOOR + T])?
        .to([back_foot, FLOOR + T])?
        .arc(-INSIDE, 90.0)?
        .to([back_foot - INSIDE, top])?
        .arc(OUTSIDE, 90.0)?
        .to([front_top, DECK + T])?
        .arc(OUTSIDE, 90.0)?
        .to([front_top - OUTSIDE, foot])?
        .arc(-INSIDE, 90.0)?
        .to([0.08726, FLOOR + T])?
        .prism(RIGHT - LEFT)
}

fn floor_cuts(edge: f64, out: f64) -> Result<Vec<Shape>, Refusal> {
    let floor = [0.0, 0.0, FLOOR - 1.0];
    let depth = T + 2.0;
    let y = |inward: f64| edge - out * inward;
    let mut cuts = Vec::new();
    for (corner, side) in [(RIGHT, 1.0), (LEFT, -1.0)] {
        cuts.push(
            Pen::new(floor, X, Y, [corner + side, y(13.5)])
                .to([corner + side, y(-1.0)])?
                .to([corner - side * 13.5, y(-1.0)])?
                .prism(depth)?,
        );
    }
    let (side_end, bottom_end) = ([-58.3, y(25.0)], [-64.3, y(32.0)]);
    let (far_bottom_end, far_side_end) = ([-178.3, y(32.0)], [-184.3, y(25.0)]);
    let anticlockwise = out < 0.0;
    let mut notch = if out < 0.0 {
        Pen::new(floor, X, Y, [-52.3, y(-1.0)])
            .to([-52.3, edge])?
            .head(180.0)
            .arc(-6.0, 90.0)?
    } else {
        Pen::new(floor, X, Y, [-58.3, y(-1.0)])
    };
    notch = notch
        .to(side_end)?
        .arc_to(bottom_end, 6.0, anticlockwise)?
        .to(far_bottom_end)?
        .arc_to(far_side_end, 6.0, anticlockwise)?;
    notch = if out < 0.0 {
        notch
            .to([-184.3, y(6.0)])?
            .arc(-6.0, 90.0)?
            .to([-190.3, y(-1.0)])?
    } else {
        notch.to([-184.3, y(-1.0)])?
    };
    cuts.push(notch.prism(depth)?);
    for x in [-21.3, -221.3] {
        cuts.push(drill([x, y(19.0), FLOOR], Z, 5.5, 3.0)?);
    }
    Ok(cuts)
}

fn cut_all(mut part: Shape, cuts: &[Shape]) -> Result<Shape, Refusal> {
    for c in cuts {
        part = cut(&part, c)?;
    }
    Ok(part)
}

pub fn build() -> Result<Shape, Refusal> {
    let (near, far) = (58.08726, 428.08726);
    let length = far - near;

    let mut cuts = Vec::new();
    for (x0, x1) in [(LEFT - 10.0, LEFT + 9.0), (RIGHT - 9.0, RIGHT + 10.0)] {
        for (y0, y1) in [(40.0, near), (far, 445.0)] {
            cuts.push(box_corners(Pnt::new(x0, y0, 57.7), Pnt::new(x1, y1, 90.0))?);
        }
    }
    cuts.extend(floor_cuts(0.08726, -1.0)?);
    cuts.extend(floor_cuts(486.08726, 1.0)?);
    let deck = DECK + T / 2.0;
    for y in [95.58726, 140.58726, 185.58726, 230.58726] {
        cuts.push(drill([-39.3, y, deck], Z, 8.0, 3.0)?);
    }
    for x in [-188.8, -123.8] {
        cuts.push(slot(x, 123.08726, 213.08726, 10.0, DECK - 2.0, DECK + T + 2.0)?);
    }
    cuts.push(drill([-151.3, 358.08726, deck], Z, 25.5, 3.0)?);
    cuts.push(drill([-61.3, 333.08726, deck], Z, 19.0, 3.0)?);
    let channel = cut_all(channel()?, &cuts)?;

    let up_to = DECK + T + INSIDE;
    let xz = [0.0, near, 0.0];
    let right_bend = Pen::new(xz, X, Z, [RIGHT, DECK])
        .to([RIGHT, DECK + T])?
        .head(0.0)
        .arc(INSIDE, 90.0)?
        .to([RIGHT + OUTSIDE, up_to])?
        .head(-90.0)
        .arc(-OUTSIDE, 90.0)?
        .prism(-length)?;
    let left_bend = Pen::new(xz, X, Z, [LEFT, DECK])
        .to([LEFT, DECK + T])?
        .head(180.0)
        .arc(-INSIDE, 90.0)?
        .to([LEFT - OUTSIDE, up_to])?
        .head(-90.0)
        .arc(OUTSIDE, 90.0)?
        .prism(-length)?;

    let left = Pen::new([LEFT - OUTSIDE, 0.0, 0.0], Y, Z, [near, up_to])
        .to([near, 104.2])?
        .to([near + 25.0, 129.2])?
        .to([far - 25.0, 129.2])?
        .to([far, 104.2])?
        .to([far, up_to])?
        .prism(T)?;
    let (tab0, tab1, tab_root) = (180.58726, 305.58726, 113.2);
    let (low, high) = (101.2, 116.2);
    let right = Pen::new([RIGHT + INSIDE, 0.0, 0.0], Y, Z, [near, up_to])
        .to([near, high - 12.5])?
        .arc(-12.5, 90.0)?
        .to([101.58726, high])?
        .to([101.58726 + high - low, low])?
        .to([tab0, low])?
        .to([tab0, tab_root])?
        .to([tab1, tab_root])?
        .to([tab1, low])?
        .to([369.58726, low])?
        .to([369.58726 + high - low, high])?
        .to([far - 12.5, high])?
        .arc(-12.5, 90.0)?
        .to([far, up_to])?
        .prism(T)?;

    let (s, c) = (FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    let flange = RIGHT + INSIDE;
    let axis_x = flange + T + INSIDE;
    let tab_bend = Pen::new([0.0, tab0, 0.0], X, Z, [flange, tab_root])
        .to([flange + T, tab_root])?
        .head(90.0)
        .arc(-INSIDE, 45.0)?
        .to([axis_x - OUTSIDE * c, tab_root + OUTSIDE * s])?
        .head(225.0)
        .arc(OUTSIDE, 45.0)?
        .prism(-(tab1 - tab0))?;

    let along_tab = [c, 0.0, s];
    let root = [axis_x - INSIDE * c, tab0, tab_root + INSIDE * s];
    let (reach, width) = (61.5, tab1 - tab0);
    let tab_pen = Pen::new(root, along_tab, Y, [0.0, 0.0]);
    let normal = tab_pen.normal();
    let tab = tab_pen
        .to([reach - 12.5, 0.0])?
        .arc(12.5, 90.0)?
        .to([reach, width - 12.5])?
        .arc(12.5, 90.0)?
        .to([0.0, width])?
        .prism(T)?;

    let at = |u: f64, w: f64| add(root, add(scale(along_tab, u), [0.0, w, 0.0]));
    let mut holes = vec![drill(at(31.0, width / 2.0), normal, 13.5, 3.0)?];
    for u in [17.0, 49.0] {
        for w in [width / 2.0 - 19.0, width / 2.0 + 19.0] {
            holes.push(drill(at(u, w), normal, 2.5, 3.0)?);
        }
    }
    let tab = cut_all(tab, &holes)?;

    let mut part = channel;
    for piece in [&right_bend, &left_bend, &left, &right, &tab_bend, &tab] {
        part = fuse(&part, piece)?;
    }
    Ok(part)
}
