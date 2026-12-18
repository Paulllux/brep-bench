//! A prism from z = 0 to z = 6 on a closed spline, the periodic uniform cubic B-spline on the eight
//! control points (−10, −5), (0, −7), (10, −5), (12, 4), (4, 7), (0, 3), (−4, 7), (−12, 4) — a bean
//! dented at the top — the spline where the prism's side meets its top rounded to radius 1: the
//! pipe a ball of radius 1 sweeps rolling round the inside of the rim touching the top and the
//! side, convex round the bean's ends and saddle-shaped through the dent.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::sync::Arc;

const POLES: [[f64; 2]; 8] = [
    [-10., -5.], [0., -7.], [10., -5.], [12., 4.], [4., 7.], [0., 3.], [-4., 7.], [-12., 4.],
];
const HEIGHT: f64 = 6.;
const ROUND: f64 = 1.;

pub fn build() -> Result<Brep, String> {
    // the periodic curve written the way cad-kernel holds a B-spline: its eight control points with
    // the first three repeated after the last, on uniform knots, so its domain [3, 11] runs once
    // round; a profile's loop that is one spline closed with no corner is read round, so the
    // prism's side, and the ball rolling along its rim, have a period
    let poles: Vec<_> = (0..POLES.len() + 3).map(|i| {
        let [x, y] = POLES[i % POLES.len()];
        [x, y, 0.]
    }).collect();
    let knots: Vec<f64> = (0..poles.len() + 4).map(|i| i as f64).collect();
    let outline = BSpline::new(3, knots, poles)?;
    // a point on the rim: the curve's, where its first and second segments join, lifted to the top
    let [x, y, _] = outline.point(4.);
    let floor = Profile { origin: [0., 0., 0.], normal: [0., 0., 1.],
                          loops: vec![vec![ProfileEdge::Spline(Arc::new(outline))]],
                          names: vec![vec!["side".into()]] };
    let boss = prism(&floor, 0., HEIGHT)?;
    // the ball rolled whole round the top rim, picked by that point; the rim is convex, so the
    // piece between the round and the rim is taken away
    let round = roll(&boss, [x, y, HEIGHT], ROUND, tolerance(boss.size()))?;
    Ok(combined(&boss, &round.piece, Op::Cut, 0.)?)
}
