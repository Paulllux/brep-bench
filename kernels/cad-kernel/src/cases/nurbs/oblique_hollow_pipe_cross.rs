//! Two pipes 60 long centred on the origin, of radii 6 and 4, one along z and one along (sin θ, 0,
//! cos θ), their outsides united and both bores cut through; the first's outside a rational
//! quadratic circle of four quarters, starting `seam` round from +x, swept along z. Its numbers
//! from `BREP_BENCH_PARAMS`.
use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, Profile, ProfileEdge};
use cad_kernel::geom::{Frame, V};
use cad_kernel::nurbs::arc;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;
use std::sync::Arc;

const UP: V = [0., 0., 1.];
const HALF: f64 = 30.;
const OUTSIDE: f64 = 6.;
const INSIDE: f64 = 4.;

/// The cylinder of radius `r` about the line through the origin along `axis`, to `half` each way.
fn rod(axis: V, r: f64, half: f64) -> Result<Brep, String> {
    Ok(prism(&disc([0.; 3], axis, r), -half, half)?)
}

pub fn build() -> Result<Brep, String> {
    let (angle, seam) = (param("angle", 37.).to_radians(), param("seam", 0.).to_radians());
    let aslant = [angle.sin(), 0., angle.cos()];
    let circle = arc(&Frame::WORLD, OUTSIDE, [seam, seam + TAU]);
    let section = Profile { origin: [0.; 3], normal: UP, names: vec![],
                            loops: vec![vec![ProfileEdge::Spline(Arc::new(circle))]] };
    let upright = prism(&section, -HALF, HALF)?;
    let outsides = combined(&upright, &rod(aslant, OUTSIDE, HALF)?, Op::Union, 0.)?;
    // the bores run past the pipes' ends
    [UP, aslant].into_iter().try_fold(outsides, |part, axis| {
        Ok(combined(&part, &rod(axis, INSIDE, HALF + 1.)?, Op::Cut, 0.)?)
    })
}
