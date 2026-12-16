//! The metric re-authoring of NIST's Complex Test Case 3, a sheet-metal enclosure, modelled anew
//! from the reference's numbers (read off its STEP file while writing this, nothing read at run
//! time), built as `integration/nist-ctc-03` is: each flat a prism of its outline the sheet's
//! thickness deep, each bend the ring between its inside and outside radii swept along the bend,
//! all united face to face, and the cut-outs cut.
//!
//! The sheet is 2 thick, bent to inside radii of 6, outside 8.
//!
//! - The channel: its section in a plane x = const, drawn by the pen and swept from x = −241.3 to
//!   −1.3: the deck on top (z = 76.2 to 78.2, y = 58.08726 to 428.08726), bent down 90° at either
//!   side into a wall (y = 50.08726 to 52.08726 in front, 434.08726 to 436.08726 behind), each wall
//!   bent out 90° at its foot into a flange on the floor (z = 0.2 to 2.2) running out to
//!   y = 0.08726 in front and to y = 486.08726 behind.
//! - Bend reliefs: the walls' top corners, with their bends, cut away above z = 57.7 within 9 of
//!   either end.
//! - The flanges on the floor: their outer corners chamfered 12.5, a notch from x = −184.3 to
//!   −58.3, 32 deep, and a hole of diameter 11 at x = −21.3 and −221.3, 19 in from the edge. The
//!   notch's inside corners are arcs of radius 6 from the end of each side, 7 short of the notch's
//!   bottom, to 6 along it: arcs through those two points, not tangent to the sides. In front the
//!   corners of its mouth are rounded to 6 as well.
//! - The deck's openings: four holes of diameter 16 at x = −39.3, 45 apart; two slots 20 wide, 90
//!   long between their ends' centres; holes of diameter 51 and 38.
//! - The side flanges, each bent up 90° off the deck's ends (x = −1.3 and −241.3) along its whole
//!   length. The left one rises to z = 129.2, its top corners chamfered 25. The right one's
//!   outline steps down to z = 101.2 in the middle, by 45° cuts, its top corners rounded to 12.5;
//!   from its middle, a tab 125 wide is bent out 45° at z = 113.2 and runs 61.5 from the bend, its
//!   tip's corners rounded to 12.5, pierced by a hole of diameter 27 and four of diameter 5.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, Profile, ProfileEdge};
use cad_kernel::geom::{Frame, V};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, cross, dot, scale, unit};
use std::f64::consts::FRAC_1_SQRT_2;

/// The sheet's thickness.
const T: f64 = 2.0;
/// The bends' inside radius, and outside.
const INSIDE: f64 = 6.0;
const OUTSIDE: f64 = INSIDE + T;
/// The deck's underside.
const DECK: f64 = 76.2;
/// The floor flanges' underside.
const FLOOR: f64 = 0.2;
/// The channel's ends.
const LEFT: f64 = -241.3;
const RIGHT: f64 = -1.3;

const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];

/// A pen drawing one closed outline in a plane, points (a, b) at o + a u + b v, its normal u × v:
/// from where it starts, straight on to a point, or round an arc turning left (a radius above
/// zero) or right (below) through an angle, from the way it heads.
struct Pen { o: V, u: V, v: V, start: [f64; 2], at: [f64; 2], heading: f64, edges: Vec<ProfileEdge> }

impl Pen {
    fn new(o: V, u: V, v: V, start: [f64; 2]) -> Pen {
        Pen { o, u, v, start, at: start, heading: 0., edges: Vec::new() }
    }

    fn normal(&self) -> V { unit(cross(self.u, self.v)) }

    fn point(&self, p: [f64; 2]) -> V { add(self.o, add(scale(self.u, p[0]), scale(self.v, p[1]))) }

    /// A line on to `q`, the pen then heading along it.
    fn to(mut self, q: [f64; 2]) -> Pen {
        let (dx, dy) = (q[0] - self.at[0], q[1] - self.at[1]);
        if dx.hypot(dy) > 1e-12 {
            self.edges.push(ProfileEdge::Line { a: self.point(self.at), b: self.point(q) });
            self.heading = dy.atan2(dx);
        }
        self.at = q;
        self
    }

    /// The pen turned to head `deg` degrees from u towards v.
    fn head(mut self, deg: f64) -> Pen {
        self.heading = deg.to_radians();
        self
    }

    /// The arc of `radius` (left above zero, right below) through `deg` degrees from where the pen
    /// is, tangent to the way it heads.
    fn arc(mut self, radius: f64, deg: f64) -> Pen {
        let (r, side) = (radius.abs(), radius.signum());
        let (s, c) = self.heading.sin_cos();
        let centre = [self.at[0] - side * r * s, self.at[1] + side * r * c];
        let a0 = (self.at[1] - centre[1]).atan2(self.at[0] - centre[0]);
        let a1 = a0 + side * deg.to_radians();
        let frame = Frame::new(self.point(centre), self.normal(), self.u);
        self.edges.push(ProfileEdge::Arc { frame, r, span: Some([a0.min(a1), a0.max(a1)]) });
        self.at = [centre[0] + r * a1.cos(), centre[1] + r * a1.sin()];
        self.heading += side * deg.to_radians();
        self
    }

    /// The shorter arc of `radius` from where the pen is to `to`, anticlockwise or not: its centre
    /// on the arc's inside, `radius` from both.
    fn arc_to(self, to: [f64; 2], radius: f64, anticlockwise: bool) -> Pen {
        let from = self.at;
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let chord = dx.hypot(dy);
        let inward = (radius * radius - chord * chord / 4.).sqrt() / chord;
        let side = if anticlockwise { 1. } else { -1. };
        let centre = [from[0] + dx / 2. - side * inward * dy, from[1] + dy / 2. + side * inward * dx];
        let a = (from[1] - centre[1]).atan2(from[0] - centre[0]);
        let b = (to[1] - centre[1]).atan2(to[0] - centre[0]);
        let mut sweep = (b - a).to_degrees() * side;
        if sweep < 0. {
            sweep += 360.;
        }
        let mut pen = self.head(a.to_degrees() + side * 90.).arc(side * radius, sweep);
        // the arc's end exactly where it was asked to end
        pen.at = to;
        pen
    }

    /// The outline closed back to its start, swept `depth` along the plane's normal (back along
    /// it where `depth` is below zero).
    fn prism(self, depth: f64) -> Result<Brep, String> {
        let pen = self.to_start();
        let profile = Profile { origin: pen.o, normal: pen.normal(), loops: vec![pen.edges], names: Vec::new() };
        Ok(prism(&profile, 0., depth)?)
    }

    fn to_start(self) -> Pen {
        let start = self.start;
        self.to(start)
    }
}

/// A round hole's tool: the cylinder of `radius` about the line through `centre` along `axis`,
/// reaching `reach` either side of it.
fn drill(centre: V, axis: V, radius: f64, reach: f64) -> Result<Brep, String> {
    let from = add(centre, scale(axis, -reach));
    Ok(prism(&disc(from, axis, radius), 0., 2. * reach)?)
}

/// An upright obround slot's tool, its ends' centres (x, y0) and (x, y1), `radius` round, from
/// z = `z0` up to `z1`.
fn slot(x: f64, y0: f64, y1: f64, radius: f64, z0: f64, z1: f64) -> Result<Brep, String> {
    Pen::new([0., 0., z0], X, Y, [x + radius, y0]).to([x + radius, y1]).arc(radius, 180.)
        .to([x - radius, y0]).arc(radius, 180.).prism(z1 - z0)
}

/// The channel's section, in the plane x = LEFT with u along y and v along z: the front flange's
/// underside from its edge, round the front foot's bend, up the wall, round the top bend, along
/// the deck's underside and so on round, back along the top.
fn channel() -> Result<Brep, String> {
    let (front_foot, front_top) = (44.08726, 58.08726);
    let (back_top, back_foot) = (428.08726, 442.08726);
    let (foot, top) = (FLOOR + T + INSIDE, DECK - INSIDE);
    Pen::new([LEFT, 0., 0.], Y, Z, [0.08726, FLOOR])
        .to([front_foot, FLOOR]).arc(OUTSIDE, 90.)
        .to([front_foot + OUTSIDE, top]).arc(-INSIDE, 90.)
        .to([back_top, DECK]).arc(-INSIDE, 90.)
        .to([back_top + INSIDE, foot]).arc(OUTSIDE, 90.)
        .to([486.08726, FLOOR]).to([486.08726, FLOOR + T]).to([back_foot, FLOOR + T]).arc(-INSIDE, 90.)
        .to([back_foot - INSIDE, top]).arc(OUTSIDE, 90.)
        .to([front_top, DECK + T]).arc(OUTSIDE, 90.)
        .to([front_top - OUTSIDE, foot]).arc(-INSIDE, 90.)
        .to([0.08726, FLOOR + T])
        .prism(RIGHT - LEFT)
}

/// The tools cutting a flange on the floor: its two outer corners chamfered 12.5, its notch and
/// its two holes, the flange's edge at y = `edge`, `out` the way out from the wall (±1).
fn floor_cuts(edge: f64, out: f64) -> Result<Vec<Brep>, String> {
    let floor = [0., 0., FLOOR - 1.];
    let depth = T + 2.;
    let y = |inward: f64| edge - out * inward;
    let mut cuts = Vec::new();
    for (corner, side) in [(RIGHT, 1.), (LEFT, -1.)] {
        cuts.push(Pen::new(floor, X, Y, [corner + side, y(13.5)]).to([corner + side, y(-1.)])
            .to([corner - side * 13.5, y(-1.)]).prism(depth)?);
    }
    // the notch from x = −184.3 to −58.3, its sides 25 long from the edge, its bottom 32 in, the
    // arcs of radius 6 between them through their ends; its outline runs clockwise in front
    // (out = −1) and anticlockwise behind, so the arcs bulge into the notch either way
    let (side_end, bottom_end) = ([-58.3, y(25.)], [-64.3, y(32.)]);
    let (far_bottom_end, far_side_end) = ([-178.3, y(32.)], [-184.3, y(25.)]);
    let anticlockwise = out < 0.;
    let mut notch = if out < 0. {
        // the mouth's corners rounded to 6
        Pen::new(floor, X, Y, [-52.3, y(-1.)]).to([-52.3, edge]).head(180.).arc(-6., 90.)
    } else {
        Pen::new(floor, X, Y, [-58.3, y(-1.)])
    };
    notch = notch.to(side_end).arc_to(bottom_end, 6., anticlockwise)
        .to(far_bottom_end).arc_to(far_side_end, 6., anticlockwise);
    notch = if out < 0. {
        notch.to([-184.3, y(6.)]).arc(-6., 90.).to([-190.3, y(-1.)])
    } else {
        notch.to([-184.3, y(-1.)])
    };
    cuts.push(notch.prism(depth)?);
    for x in [-21.3, -221.3] {
        cuts.push(drill([x, y(19.), FLOOR], Z, 5.5, 3.)?);
    }
    Ok(cuts)
}

/// `part` less each of `cuts` in turn.
fn cut_all(part: Brep, cuts: &[Brep]) -> Result<Brep, String> {
    cuts.iter().try_fold(part, |p, c| Ok(combined(&p, c, Op::Cut, 0.)?))
}

pub fn build() -> Result<Brep, String> {
    let (near, far) = (58.08726, 428.08726); // the deck's sides, where the side bends run
    let length = far - near;

    // the channel, its reliefs, the floor flanges' cut-outs and the deck's openings
    let mut cuts = Vec::new();
    for (x0, x1) in [(LEFT - 10., LEFT + 9.), (RIGHT - 9., RIGHT + 10.)] {
        for (y0, y1) in [(40., near), (far, 445.)] {
            cuts.push(block([x0, y0, 57.7], [x1, y1, 90.])?);
        }
    }
    cuts.extend(floor_cuts(0.08726, -1.)?);
    cuts.extend(floor_cuts(486.08726, 1.)?);
    let deck = DECK + T / 2.;
    for y in [95.58726, 140.58726, 185.58726, 230.58726] {
        cuts.push(drill([-39.3, y, deck], Z, 8., 3.)?);
    }
    for x in [-188.8, -123.8] {
        cuts.push(slot(x, 123.08726, 213.08726, 10., DECK - 2., DECK + T + 2.)?);
    }
    cuts.push(drill([-151.3, 358.08726, deck], Z, 25.5, 3.)?);
    cuts.push(drill([-61.3, 333.08726, deck], Z, 19., 3.)?);
    let channel = cut_all(channel()?, &cuts)?;

    // the side bends, up off the deck's ends: their sections in the plane y = `near` (u along x, v
    // along z, so the plane faces −y), swept to `far`
    let up_to = DECK + T + INSIDE;
    let xz = [0., near, 0.];
    let right_bend = Pen::new(xz, X, Z, [RIGHT, DECK]).to([RIGHT, DECK + T]).head(0.).arc(INSIDE, 90.)
        .to([RIGHT + OUTSIDE, up_to]).head(-90.).arc(-OUTSIDE, 90.).prism(-length)?;
    let left_bend = Pen::new(xz, X, Z, [LEFT, DECK]).to([LEFT, DECK + T]).head(180.).arc(-INSIDE, 90.)
        .to([LEFT - OUTSIDE, up_to]).head(-90.).arc(OUTSIDE, 90.).prism(-length)?;

    // the side flanges: their outlines in a plane x = const (u along y, v along z), the sheet deep
    let left = Pen::new([LEFT - OUTSIDE, 0., 0.], Y, Z, [near, up_to]).to([near, 104.2])
        .to([near + 25., 129.2]).to([far - 25., 129.2]).to([far, 104.2]).to([far, up_to]).prism(T)?;
    let (tab0, tab1, tab_root) = (180.58726, 305.58726, 113.2);
    let (low, high) = (101.2, 116.2);
    let right = Pen::new([RIGHT + INSIDE, 0., 0.], Y, Z, [near, up_to]).to([near, high - 12.5]).arc(-12.5, 90.)
        .to([101.58726, high]).to([101.58726 + high - low, low]).to([tab0, low]).to([tab0, tab_root])
        .to([tab1, tab_root]).to([tab1, low]).to([369.58726, low]).to([369.58726 + high - low, high])
        .to([far - 12.5, high]).arc(-12.5, 90.).to([far, up_to]).prism(T)?;

    // the tab's bend, 45° out off the right flange's top at z = `tab_root`, and the tab
    let (s, c) = (FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    let flange = RIGHT + INSIDE; // the right flange's inside face
    let axis_x = flange + T + INSIDE;
    let tab_bend = Pen::new([0., tab0, 0.], X, Z, [flange, tab_root]).to([flange + T, tab_root]).head(90.)
        .arc(-INSIDE, 45.).to([axis_x - OUTSIDE * c, tab_root + OUTSIDE * s]).head(225.)
        .arc(OUTSIDE, 45.).prism(-(tab1 - tab0))?;
    // the tab on its inside face (u along it, v along y), from the bend's end, swept the sheet's
    // thickness along its normal
    let along_tab = [c, 0., s];
    let root = [axis_x - INSIDE * c, tab0, tab_root + INSIDE * s];
    let (reach, width) = (61.5, tab1 - tab0);
    let tab_pen = Pen::new(root, along_tab, Y, [0., 0.]);
    let normal = tab_pen.normal();
    debug_assert!(dot(normal, [-c, 0., s]) > 0.);
    let tab = tab_pen.to([reach - 12.5, 0.]).arc(12.5, 90.).to([reach, width - 12.5]).arc(12.5, 90.)
        .to([0., width]).prism(T)?;
    let at = |u: f64, w: f64| add(root, add(scale(along_tab, u), [0., w, 0.]));
    let mut holes = vec![drill(at(31., width / 2.), normal, 13.5, 3.)?];
    for u in [17., 49.] {
        for w in [width / 2. - 19., width / 2. + 19.] {
            holes.push(drill(at(u, w), normal, 2.5, 3.)?);
        }
    }
    let tab = cut_all(tab, &holes)?;

    [right_bend, left_bend, left, right, tab_bend, tab].iter()
        .try_fold(channel, |part, piece| Ok(combined(&part, piece, Op::Union, 0.)?))
}
