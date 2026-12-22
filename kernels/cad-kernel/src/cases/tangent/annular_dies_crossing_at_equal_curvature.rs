//! Two rings about z on the plane z = 0 whose tops are turned from the meridians ρ = 4 + t − t⁵/5,
//! z = 2 ± 2t³/3, −1 ≤ t ≤ 1, united: the tops cross on the circle ρ = 4, z = 2, where they agree
//! to second order.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{revolve, Profile, ProfileEdge};
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;
use std::sync::Arc;

/// The meridian's Bézier ordinates of degree 5 over −1 ≤ t ≤ 1: ρ, and 15 times its height above 2
/// for the upper sign.
const RHO: [f64; 6] = [3.2, 3.2, 4., 4., 4.8, 4.8];
const RISE: [f64; 6] = [-10., 2., 2., -2., -2., 10.];

fn die(sign: f64) -> Result<Brep, String> {
    let poles: Vec<[f64; 3]> = (0..6).map(|i| [RHO[i], 0., 2. + sign * RISE[i] / 15.]).collect();
    let (inner, outer) = (poles[0], poles[5]);
    let (a, b) = ([inner[0], 0., 0.], [outer[0], 0., 0.]);
    let top = BSpline::new(5, [[0.; 6], [1.; 6]].concat(), poles)?;
    // the two tops leave their crossing so nearly together that it is not to be found by meeting
    // them: each meridian is drawn in two, from t = −1 to 0 and on to 1, the crossing an edge of both
    let [inner_half, outer_half] = [[0., 0.5], [0.5, 1.]].map(|part| Arc::new(top.segment(part)));
    let section = Profile { origin: a, normal: [0., -1., 0.], names: vec![], loops: vec![vec![
        ProfileEdge::Line { a, b },
        ProfileEdge::Line { a: b, b: outer },
        ProfileEdge::Spline(inner_half),
        ProfileEdge::Spline(outer_half),
        ProfileEdge::Line { a: inner, b: a },
    ]] };
    Ok(revolve(&section, [0.; 3], [0., 0., 1.], TAU)?)
}

pub fn build() -> Result<Brep, String> {
    Ok(combined(&die(1.)?, &die(-1.)?, Op::Union, 0.)?)
}
