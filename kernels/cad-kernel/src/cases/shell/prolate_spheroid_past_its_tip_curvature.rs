//! The solid prolate spheroid (x² + y²)/16 + z²/100 ≤ 1 hollowed to a closed wall `thickness`
//! thick: past 8/5, the least radius of curvature, at its tips, the cavity ends in two points. Its
//! number from `BREP_BENCH_PARAMS`.
//!
//! Built round the kernel's shell, which refuses a wall thicker than a curved face's own radius of
//! curvature (`offset::shelled`: "its sweep folds where the bspline curves tighter than that"). So
//! the cavity is drawn: the meridian moved in along its normals, cut off where they reach the
//! axis, interpolated and turned about z, and taken out of the spheroid.
use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{ellipsoid, revolve, Profile, ProfileEdge};
use cad_kernel::nurbs::interpolate;
use cad_kernel::topo::Brep;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const EQUATOR: f64 = 4.;
const POLE: f64 = 10.;
const UP: [f64; 3] = [0., 0., 1.];
/// How many spans the moved meridian, no spline itself, is interpolated over in degree 7.
const SPANS: usize = 96;

pub fn build() -> Result<Brep, String> {
    let wall = param("thickness", 2.);
    let spheroid = ellipsoid([0.; 3], UP, [1., 0., 0.], [EQUATOR, EQUATOR, POLE])?;
    // the meridian (4 sin a, −10 cos a), from the lower tip to the upper, moved `wall` in along its
    // normal (10 sin a, −4 cos a) / w
    let w = |a: f64| (POLE * a.sin()).hypot(EQUATOR * a.cos());
    let moved = |a: f64| [(EQUATOR - wall * POLE / w(a)) * a.sin(), 0.,
                          -(POLE - wall * EQUATOR / w(a)) * a.cos()];
    // the normal from `a` reaches the axis after 4 w / 10, less than `wall` short of where w is
    // 10/4 of it: the moved meridian runs from there, or from the tip where it is nowhere so
    let across = (wall * POLE / EQUATOR).powi(2) - EQUATOR.powi(2);
    let from = (across.max(0.) / (POLE.powi(2) - EQUATOR.powi(2))).sqrt().asin();
    let at: Vec<f64> =
        (0..=SPANS).map(|i| from + (PI - 2. * from) * i as f64 / SPANS as f64).collect();
    let mut points: Vec<[f64; 3]> = at.iter().map(|&a| moved(a)).collect();
    // both its ends on the axis itself, where rounding leaves them a hair off it
    (points[0][0], points[SPANS][0]) = (0., 0.);
    let (low, high) = (points[0], points[SPANS]);
    let side = interpolate(&points, &at, 7).ok_or("the moved meridian not interpolated")?;
    let half = Profile { origin: low, normal: [0., -1., 0.], names: vec![], loops: vec![vec![
        ProfileEdge::Spline(Arc::new(side)),
        ProfileEdge::Line { a: high, b: low },
    ]] };
    Ok(combined(&spheroid, &revolve(&half, [0.; 3], UP, TAU)?, Op::Cut, 0.)?)
}
