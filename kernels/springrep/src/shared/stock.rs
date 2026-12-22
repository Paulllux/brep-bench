//! Stock shared by the drilling, blending and offset cases.
use super::{at, boolean::between, draft::draft_up, e};
use springrep::blend::{fillet, fillet_edges};
use springrep::boolean::{difference, split, union};
use springrep::math::{Frame, Vec3};
use springrep::pick::convex_edges;
use springrep::primitive::{cone, cylinder};
use springrep::topo::Brep;

pub const UPRIGHT: [(&str, &str); 4] = [
    ("box.u_max", "box.v_max"),
    ("box.u_min", "box.v_max"),
    ("box.u_min", "box.v_min"),
    ("box.u_max", "box.v_min"),
];

pub fn drilled_block(
    size: [f64; 3],
    [x, y]: [f64; 2],
    radius: f64,
    tilt: f64,
    turn: f64,
) -> Result<Brep, String> {
    let b = between([0.; 3], size, "box")?;
    let (s, c) = tilt.to_radians().sin_cos();
    let (sy, cx) = turn.to_radians().sin_cos();
    let axis = Vec3::new(s * cx, s * sy, c);
    let mid = Vec3::new(x, y, size[2] / 2.);
    // Extend even the high side of the oblique rim past the stock.
    let reach = (size[2] / 2. + radius + 1.) / c;
    let base = Frame::new(mid - axis * reach, axis, Vec3::new(-sy, cx, 0.)).map_err(e)?;
    let drill = cylinder(&base, radius, 2. * reach, "hole").map_err(e)?;
    difference(&b, &drill).map_err(e)
}

pub fn countersunk() -> Result<Brep, String> {
    let plate = between([-20., -20., 0.], [20., 20., 10.], "plate")?;
    let drill = cylinder(&at([0., 0., -1.]), 4., 12., "bore").map_err(e)?;
    let sink = cone(&at([0., 0., 2.]), 0., 9., 9., "sink").map_err(e)?;
    difference(&difference(&plate, &drill).map_err(e)?, &sink).map_err(e)
}

pub fn corner_cut(size: [f64; 3], intercept: f64) -> Result<Brep, String> {
    let b = between([0.; 3], size, "box")?;
    split(&b, Vec3::X * intercept, Vec3::new(2., 3., 6.))
        .map(|(kept, _)| kept)
        .map_err(e)
}

pub fn every_edge(b: &Brep, radius: f64) -> Result<Brep, String> {
    let edges = convex_edges(b).map_err(e)?;
    fillet_edges(b, &edges, radius, "round").map_err(e)
}

pub fn slanted_end() -> Result<Brep, String> {
    let b = between([0.; 3], [40., 20., 12.], "box")?;
    let normal = Vec3::new(1., 20f64.to_radians().tan(), 15f64.to_radians().tan());
    split(&b, Vec3::X * 40., -normal)
        .map(|(kept, _)| kept)
        .map_err(e)
}

pub fn rounded_front() -> Result<Brep, String> {
    let b = between([0.; 3], [30., 20., 12.], "box")?;
    fillet(&b, &[("box.v_min", "box.end")], 4., "round").map_err(e)
}

pub fn drafted(
    [x, y]: [f64; 2],
    base: f64,
    height: f64,
    degrees: f64,
    rounded: bool,
) -> Result<Brep, String> {
    let b = between([-x, -y, base], [x, y, base + height], "box")?;
    let mut sides = vec!["box.u_min", "box.u_max", "box.v_min", "box.v_max"];
    let stock = if rounded {
        sides.extend([
            "round.round_0",
            "round.round_1",
            "round.round_2",
            "round.round_3",
        ]);
        fillet(&b, &UPRIGHT, 5., "round").map_err(e)?
    } else {
        b
    };
    draft_up(&stock, &sides, base, degrees)
}

pub fn boss() -> Result<Brep, String> {
    let plate = between([-30., -25., 0.], [30., 25., 5.], "plate")?;
    union(&plate, &drafted([15., 10.], 5., 12., 5., true)?).map_err(e)
}
