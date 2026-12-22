//! Two pipes 60 long centred on the origin, of radii 6 and 4, one along z and one along (sin θ, 0,
//! cos θ), their outsides united and both bores cut through; the first's outside a rational
//! quadratic circle of four quarters, starting `seam` round from +x, swept along z. Its numbers
//! from `BREP_BENCH_PARAMS`.
use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, Profile, ProfileEdge};
use cad_kernel::geom::V;
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const UP: V = [0., 0., 1.];
const HALF: f64 = 30.;
const OUTSIDE: f64 = 6.;
const INSIDE: f64 = 4.;
/// The unit circle's control polygon, the square round it from +x: its corners weighted 1/√2.
const SQUARE: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.],
                               [0., -1.], [1., -1.], [1., 0.]];

/// The cylinder of radius `r` about the line through the origin along `axis`, to `half` each way.
fn rod(axis: V, r: f64, half: f64) -> Result<Brep, String> {
    Ok(prism(&disc([0.; 3], axis, r), -half, half)?)
}

pub fn build() -> Result<Brep, String> {
    let (angle, seam) = (param("angle", 37.).to_radians(), param("seam", 0.).to_radians());
    let aslant = [angle.sin(), 0., angle.cos()];
    let (s, c) = seam.sin_cos();
    let poles = SQUARE.map(|[x, y]| [OUTSIDE * (c * x - s * y), OUTSIDE * (s * x + c * y), 0.]);
    let weights = (0..9).map(|i| if i % 2 == 1 { FRAC_1_SQRT_2 } else { 1. }).collect();
    let knots = vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.];
    let circle = BSpline::rational(2, knots, poles.to_vec(), weights)?;
    let section = Profile { origin: [0.; 3], normal: UP, names: vec![],
                            loops: vec![vec![ProfileEdge::Spline(Arc::new(circle))]] };
    let outsides = combined(&prism(&section, -HALF, HALF)?, &rod(aslant, OUTSIDE, HALF)?, Op::Union, 0.)?;
    // the bores run past the pipes' ends
    [UP, aslant].into_iter().try_fold(outsides, |part, axis| {
        Ok(combined(&part, &rod(axis, INSIDE, HALF + 1.)?, Op::Cut, 0.)?)
    })
}
