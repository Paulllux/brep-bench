//! NIST CTC-05, a turned part drawn in inches and built here in millimetres (1" = 25.4), its axis
//! the z axis. A flange Ø22 × 1 with flats at x = ±10.375 carries a hub Ø12 up to z = 5, its top
//! rim chamfered 1/4; a bar 5.5 wide runs across the flange along x, from flat to flat, its crown
//! an R8 arc about z = −5.75 cut flat at z = 2.15, with a slot 1.5 wide (floor at 1.8) in each end
//! from x = ±8 out and two Ø5/16 drills 1.2 deep with 118° points in each slot's floor, at x = ±8
//! and ±9.25. All the bar's and hub's roots are rounded R1/4: the bar's walls to the flange and to
//! the hub, the hub to the flange (the three rounds closing in a ball at each corner), and the hub
//! to the crown and to the flat. Underneath, a bore Ø10 rises to z = 4, its mouth chamfered 3/8,
//! and ten Ø3/4 bolt holes counterbored Ø1.5 × 1/2 stand on the 17.5 circle every 30° but where
//! the bar runs.
//!
//! On the hub stands a block up to z = 11: a wing 2 thick leaning back 12.5°, its front at
//! y = −3.33 at z = 5, from x = −3.5 to 3.5, and behind it a core 5 wide out to an R5 arc about
//! y = −2. Its foot is rounded R1/4 all round, each round carried on past the block's convex
//! corners until it meets the next. Each wing end is drilled Ø27/64 1.2 deep with a 118° point at
//! z = 6.75, 8.125 and 9.5, on the wing's mid-plane. Two characters are engraved 0.08 deep in the
//! core's +x side. On the block a shaft Ø2.5 rises to z = 19, its foot rounded R1/4 and its top
//! chamfered 1/4.
//!
//! Settled from the STEP file: every dimension above (the bar's crown and flat, the wing's lean
//! and its front at the hub's top, the drills' spacing up the wing), that the foot rounds are
//! carried past the convex corners and trimmed where they meet (the reference's front face runs
//! 0.15 past the wing's ends), and the two characters' outlines, taken point for point.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use springrep::blend::fillet;
use springrep::boolean::{difference, half_space, intersection, union};
use springrep::math::{Frame, Vec2, Vec3};
use springrep::primitive::{block, cone, cylinder};
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::{extrude, revolve};
use springrep::topo::Brep;

use crate::shared::{arc_to, at, e, frame};

/// An inch, in millimetres.
const IN: f64 = 25.4;
/// The radius of every round.
const R: f64 = 0.25 * IN;
/// The hub's radius and the height of its top.
const HUB: f64 = 6. * IN;
const HUB_TOP: f64 = 5. * IN;

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The solid turned a whole turn about the z axis from `segments`, a closed meridian in (ρ, z).
fn turned(segments: Vec<NamedSegment>, feature: &str) -> Result<Brep, String> {
    let plane = Frame::new(Vec3::ZERO, Vec3::new(0., -1., 0.), Vec3::X).map_err(e)?;
    revolve(&Profile::outline(segments), &plane, Vec3::ZERO, Vec3::Z, TAU, feature).map_err(e)
}

/// The closed outline through `points` in turn, its edges named `name`.
fn polygon(points: &[Vec2], name: &str) -> Vec<NamedSegment> {
    (0..points.len())
        .map(|i| NamedSegment::line(points[i], points[(i + 1) % points.len()], name))
        .collect()
}

/// The prism of `profile`, drawn in (y, z), from x = `x0` to `x1`.
fn along_x(profile: &Profile, x0: f64, x1: f64, feature: &str) -> Result<Brep, String> {
    let f = frame([x0, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    extrude(profile, &f, x1 - x0, feature).map_err(e)
}

/// A drill of radius `r` into the solid at `mouth` along `dir`, `depth` at full diameter, then a
/// 118° point.
fn drill(mouth: [f64; 3], dir: [f64; 3], r: f64, depth: f64) -> Result<Brep, String> {
    let d = Vec3::from_array(dir);
    let bottom = Vec3::from_array(mouth) + d * depth;
    let out = Frame::from_axis(bottom, -d).map_err(e)?;
    let bore = cylinder(&out, r, depth + 10., "drill").map_err(e)?;
    let tip = Frame::from_axis(bottom, d).map_err(e)?;
    let point = cone(&tip, r, 0., r / 59f64.to_radians().tan(), "drill").map_err(e)?;
    union(&bore, &point).map_err(e)
}

/// The flange, the hub and the bar, their roots rounded.
fn flange_hub_and_bar() -> Result<Brep, String> {
    let (rf, tf, c) = (11. * IN, 1. * IN, 0.25 * IN);
    let mut body = turned(
        vec![
            NamedSegment::line(p(0., 0.), p(rf, 0.), "bottom"),
            NamedSegment::line(p(rf, 0.), p(rf, tf), "rim"),
            NamedSegment::line(p(rf, tf), p(HUB, tf), "top"),
            NamedSegment::line(p(HUB, tf), p(HUB, HUB_TOP - c), "hub"),
            NamedSegment::line(p(HUB, HUB_TOP - c), p(HUB - c, HUB_TOP), "hub_chamfer"),
            NamedSegment::line(p(HUB - c, HUB_TOP), p(0., HUB_TOP), "hub_top"),
            NamedSegment::line(p(0., HUB_TOP), p(0., 0.), "axis"),
        ],
        "turn",
    )?;
    // The bar in (y, z): the R8 crown meets its walls at z and its flat at ±u.
    let (w, rc, zc, flat) = (2.75 * IN, 8. * IN, -5.75 * IN, 2.15 * IN);
    let z = zc + (rc * rc - w * w).sqrt();
    let u = (rc * rc - (flat - zc).powi(2)).sqrt();
    let bar = Profile::outline(vec![
        NamedSegment::line(p(-w, 12.), p(w, 12.), "base"),
        NamedSegment::line(p(w, 12.), p(w, z), "wall"),
        arc_to(p(0., zc), p(w, z), p(u, flat), true, "crown"),
        NamedSegment::line(p(u, flat), p(-u, flat), "flat"),
        arc_to(p(0., zc), p(-u, flat), p(-w, z), true, "crown"),
        NamedSegment::line(p(-w, z), p(-w, 12.), "wall"),
    ]);
    body = union(&body, &along_x(&bar, -12. * IN, 12. * IN, "bar")?).map_err(e)?;
    for sx in [1., -1.] {
        let past = half_space(&body, Vec3::new(sx * 10.375 * IN, 0., 0.), Vec3::new(sx, 0., 0.))
            .map_err(e)?;
        body = difference(&body, &past).map_err(e)?;
    }
    // Round the whole joint with the hub before rounding both parts into the flange.
    let web = [("turn.hub", "bar.wall"), ("turn.hub", "bar.crown"), ("turn.hub", "bar.flat")];
    body = fillet(&body, &web, R, "web").map_err(e)?;
    let roots = [("turn.hub", "turn.top"), ("bar.wall", "turn.top")];
    fillet(&body, &roots, R, "root").map_err(e)
}

/// The block on the hub, its foot rounded, and the shaft on it.
fn block_and_shaft(body: Brep) -> Result<Brep, String> {
    let lean = 12.5f64.to_radians();
    let front = |z: f64| -3.33 * IN + (z - HUB_TOP) * lean.tan();
    let thick = 2. * IN / lean.cos();
    let (xw, top) = (3.5 * IN, 11. * IN);
    // the wing, and the core behind it, both from inside the hub to past the top
    let (z0, z1) = (112., 300.);
    let wing = Profile::outline(polygon(
        &[
            p(front(z0), z0),
            p(front(z0) + thick, z0),
            p(front(z1) + thick, z1),
            p(front(z1), z1),
        ],
        "face",
    ));
    let wing = along_x(&wing, -xw, xw, "wing")?;
    let above = block(&at([-150., -150., top]), Vec3::new(300., 300., 100.), "top").map_err(e)?;
    let wing = difference(&wing, &above).map_err(e)?;
    // The core is the common part of a straight strip and a wider post with the R5 back.
    // Round each on the hub before intersecting them so the rounds run past the corners
    // and trim one another there. The front at y = −45 is inside the wing.
    let (xc, yc, ra) = (2.5 * IN, -2. * IN, 5. * IN);
    let rounded = |w: f64, y: f64, end: NamedSegment, face: &str| -> Result<Brep, String> {
        let outline = Profile::outline(vec![
            NamedSegment::line(p(-w, -45.), p(w, -45.), "inner"),
            NamedSegment::line(p(w, -45.), p(w, y), "side"),
            end,
            NamedSegment::line(p(-w, y), p(-w, -45.), "side"),
        ]);
        let post = extrude(&outline, &at([0., 0., 108.]), 210., "core").map_err(e)?;
        let post = difference(&post, &above).map_err(e)?;
        let joined = union(&body, &post).map_err(e)?;
        fillet(&joined, &[("turn.hub_top", face)], R, "foot").map_err(e)
    };
    let end = NamedSegment::line(p(xc, 90.), p(-xc, 90.), "end");
    let sides = rounded(xc, 90., end, "core.side")?;
    let ya = yc + (ra * ra - xw * xw).sqrt();
    let arc = arc_to(p(0., yc), p(xw, ya), p(-xw, ya), true, "arc");
    let rear = rounded(xw, ya, arc, "core.arc")?;
    let core = intersection(&sides, &rear).map_err(e)?;
    let mut body = union(&body, &wing).map_err(e)?;
    // the wing's foot rounds, its front and back, then its ends, each carried on past the wing's
    // corners and trimmed where it meets the next
    body = fillet(&body, &[("turn.hub_top", "wing.face")], R, "foot").map_err(e)?;
    let ends = [("turn.hub_top", "wing.start"), ("turn.hub_top", "wing.end")];
    body = fillet(&body, &ends, R, "foot").map_err(e)?;
    body = union(&body, &core).map_err(e)?;
    // the shaft, its foot rounded
    let (rs, end, c) = (1.25 * IN, 19. * IN, 0.25 * IN);
    let shaft = turned(
        vec![
            NamedSegment::line(p(0., 270.), p(rs, 270.), "base"),
            NamedSegment::line(p(rs, 270.), p(rs, end - c), "side"),
            NamedSegment::line(p(rs, end - c), p(rs - c, end), "chamfer"),
            NamedSegment::line(p(rs - c, end), p(0., end), "end"),
            NamedSegment::line(p(0., end), p(0., 270.), "axis"),
        ],
        "shaft",
    )?;
    body = union(&body, &shaft).map_err(e)?;
    body = fillet(&body, &[("shaft.side", "top.start")], R, "neck").map_err(e)?;
    // the drills into the wings' ends, up the wing's mid-plane
    for z in [6.75 * IN, 8.125 * IN, 9.5 * IN] {
        let y = front(z) + thick / 2.;
        for sx in [1., -1.] {
            let d = drill([sx * xw, y, z], [-sx, 0., 0.], 27. / 128. * IN, 1.2 * IN)?;
            body = difference(&body, &d).map_err(e)?;
        }
    }
    Ok(body)
}

pub fn build() -> Result<Brep, String> {
    let mut body = flange_hub_and_bar()?;
    // the bore from below, its mouth chamfered 3/8
    let (rb, roof, c) = (5. * IN, 4. * IN, 0.375 * IN);
    let bore = turned(
        vec![
            NamedSegment::line(p(0., -5.), p(rb + c + 5., -5.), "mouth"),
            NamedSegment::line(p(rb + c + 5., -5.), p(rb, c), "chamfer"),
            NamedSegment::line(p(rb, c), p(rb, roof), "wall"),
            NamedSegment::line(p(rb, roof), p(0., roof), "roof"),
            NamedSegment::line(p(0., roof), p(0., -5.), "axis"),
        ],
        "bore",
    )?;
    body = difference(&body, &bore).map_err(e)?;
    // ten counterbored bolt holes on the 17.5 circle, every 30° but where the bar runs
    for k in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        let a = (30. * k as f64).to_radians();
        let (x, y) = (8.75 * IN * a.cos(), 8.75 * IN * a.sin());
        let hole = cylinder(&at([x, y, -5.]), 0.375 * IN, 20., "bolt").map_err(e)?;
        let cbore = cylinder(&at([x, y, 0.5 * IN]), 0.75 * IN, 20., "cbore").map_err(e)?;
        body = difference(&body, &union(&hole, &cbore).map_err(e)?).map_err(e)?;
    }
    // the slots in the bar's ends, and the drills in their floors
    let (xs, ys, floor) = (8. * IN, 0.75 * IN, 1.8 * IN);
    for sx in [1., -1.] {
        let slot = Profile::outline(vec![
            NamedSegment::line(p(xs, -ys), p(300., -ys), "slot"),
            NamedSegment::line(p(300., -ys), p(300., ys), "slot"),
            NamedSegment::line(p(300., ys), p(xs, ys), "slot"),
            NamedSegment::arc(p(xs, 0.), ys, FRAC_PI_2, PI, "slot"),
        ]);
        let f = frame([0., 0., floor], [0., 0., 1.], [sx, 0., 0.])?;
        body = difference(&body, &extrude(&slot, &f, 20., "slot").map_err(e)?).map_err(e)?;
        for x in [xs, 9.25 * IN] {
            let d = drill([sx * x, 0., floor], [0., 0., -1.], 5. / 32. * IN, 1.2 * IN)?;
            body = difference(&body, &d).map_err(e)?;
        }
    }
    body = block_and_shaft(body)?;
    // the two characters engraved 0.08 deep in the core's +x side
    let floor = frame([2.42 * IN, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    for glyph in [LOWER, UPPER] {
        let segs = glyph.iter().map(|g| g.segment()).collect();
        let cut = extrude(&Profile::outline(segs), &floor, 5., "engraving").map_err(e)?;
        body = difference(&body, &cut).map_err(e)?;
    }
    Ok(body)
}

/// A piece of an engraved character's outline in (y, z), in millimetres as the STEP file has it:
/// a line between two points, or an arc about a centre from one point to another, anticlockwise
/// seen from +x if the flag is set.
#[derive(Clone, Copy)]
enum G {
    Line((f64, f64), (f64, f64)),
    Arc((f64, f64), (f64, f64), (f64, f64), bool),
}

impl G {
    fn segment(self) -> NamedSegment {
        match self {
            G::Line(a, b) => NamedSegment::line(p(a.0, a.1), p(b.0, b.1), "engraving"),
            G::Arc(c, a, b, ccw) => {
                // the centre as given, set on the chord's bisector so both ends lie on the arc
                let (a, b) = (p(a.0, a.1), p(b.0, b.1));
                let mid = (a + b) * 0.5;
                let across = (b - a).perp() * (1. / (b - a).norm());
                let c = mid + across * (p(c.0, c.1) - mid).dot(across);
                arc_to(c, a, b, ccw, "engraving")
            }
        }
    }
}

/// The lower character.
const LOWER: &[G] = &[
    G::Line((31.75, 219.3443849), (31.75, 216.2418924)),
    G::Line((31.75, 216.2418924), (43.5889893, 216.2418924)),
    G::Line((43.5889893, 216.2418924), (43.5889893, 209.8326071)),
    G::Line((43.5889893, 209.8326071), (46.75, 209.8326071)),
    G::Line((46.75, 209.8326071), (46.75, 235.4358695)),
    G::Arc((42.2032770, 235.4358695), (46.75, 235.4358695), (37.6695802, 235.0919466), true),
    G::Line((37.6695802, 235.0919466), (37.6695802, 226.0401015)),
    G::Arc((36.2582868, 226.1628143), (37.6695802, 226.0401015), (34.8531769, 225.9826099), false),
    G::Line((34.8531769, 225.9826099), (34.8531769, 240.6940758)),
    G::Arc((35.9457377, 240.6940758), (34.8531769, 240.6940758), (35.9457377, 241.7866366), false),
    G::Line((35.9457377, 241.7866366), (46.75, 241.7866366)),
    G::Line((46.75, 241.7866366), (46.75, 244.9189015)),
    G::Line((46.75, 244.9189015), (35.9457377, 244.9189015)),
    G::Arc((35.9457377, 240.7231638), (35.9457377, 244.9189015), (31.75, 240.7231638), true),
    G::Line((31.75, 240.7231638), (31.75, 225.5226772)),
    G::Arc((36.2614641, 226.2411028), (31.75, 225.5226772), (40.7729282, 225.5226772), true),
    G::Line((40.7729282, 225.5226772), (40.7729282, 235.1494382)),
    G::Arc((42.1833062, 235.1494382), (40.7729282, 235.1494382), (43.5889893, 235.0344550), false),
    G::Line((43.5889893, 235.0344550), (43.5889893, 219.3443849)),
    G::Line((43.5889893, 219.3443849), (31.75, 219.3443849)),
];

/// The upper character.
const UPPER: &[G] = &[
    G::Line((31.75, 266.7), (31.75, 263.5975076)),
    G::Line((31.75, 263.5975076), (42.9934846, 263.5975076)),
    G::Arc((42.9934846, 263.0576365), (42.9934846, 263.5975076), (43.3590230, 262.6603426), false),
    G::Line((43.3590230, 262.6603426), (33.0694245, 253.1931876)),
    G::Arc((35.2671419, 250.4472223), (33.0694245, 253.1931876), (35.2671419, 246.9300804), true),
    G::Line((35.2671419, 246.9300804), (46.75, 246.9300804)),
    G::Line((46.75, 246.9300804), (46.75, 250.0623453)),
    G::Line((46.75, 250.0623453), (35.3418554, 250.0623453)),
    G::Arc((35.3071659, 250.4755335), (35.3418554, 250.0623453), (35.0256516, 250.7799635), false),
    G::Line((35.0256516, 250.7799635), (46.1260780, 261.0448149)),
    G::Arc((43.9120917, 263.4390232), (46.1260780, 261.0448149), (43.9120917, 266.7), true),
    G::Line((43.9120917, 266.7), (31.75, 266.7)),
];
