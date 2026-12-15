//! An obround vane standing on a spherical crown, with its whole foot rounded.
//!
//! The ball's contact with the vane crosses each seam in a different section
//! from the foot. Give the ball one continuous wall to follow, extruded from the
//! exact rational quadratic profile. Roll one half between the tips, where the
//! sections lie in the symmetry plane y = 0, and join it to its reflection.
use crate::sketch::named;
use cad_kernel::boolean::{combined, glued, Op};
use cad_kernel::build::{kept, prism, revolve, Profile, ProfileEdge};
use cad_kernel::fillet::roll;
use cad_kernel::geom::{tolerance, Frame, Rigid};
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

const DISC_RADIUS: f64 = 100.;
const RIM_HEIGHT: f64 = 3.;
const CROWN_RADIUS: f64 = 800.;
/// The vane's plan: within `HALF_WIDTH` of the segment from `(START, 0)` to `(END, 0)`.
const START: f64 = 22.;
const END: f64 = 88.;
const HALF_WIDTH: f64 = 2.;
const FOOT: f64 = 1.;
const TOP: f64 = 31.;
const ROUND: f64 = 2.;

/// Revolve the radial section through half a turn to get the disc on y ≥ 0.
fn disc(below: f64) -> Result<Brep, String> {
    let at = |x: f64, z: f64| [x, 0., z];
    let crown = Frame::new(at(0., below), [0., -1., 0.], [1., 0., 0.]);
    let from = (RIM_HEIGHT - below).atan2(DISC_RADIUS);
    let peak = below + CROWN_RADIUS;
    let edges = vec![
        ProfileEdge::Line { a: at(0., 0.), b: at(DISC_RADIUS, 0.) },
        ProfileEdge::Line { a: at(DISC_RADIUS, 0.), b: at(DISC_RADIUS, RIM_HEIGHT) },
        ProfileEdge::Arc { frame: crown, r: CROWN_RADIUS, span: Some([from, FRAC_PI_2]) },
        ProfileEdge::Line { a: at(0., peak), b: at(0., 0.) },
    ];
    let section = Profile { origin: at(0., 0.), normal: [0., -1., 0.],
                            loops: vec![edges], names: Vec::new() };
    Ok(revolve(&section, [0., 0., 0.], [0., 0., 1.], PI)?)
}

/// Start at the lower tangent on the right, so the seam is on the discarded
/// half. Each quarter circle has weight cos(π/4) on its middle pole. The
/// straight spans have unit weights and run at the arcs' endpoint speed.
fn vane() -> Result<Brep, String> {
    let (a, b, r) = (START, END, HALF_WIDTH);
    let mid = (a + b) / 2.;
    let w = FRAC_1_SQRT_2;
    let plan = [
        (b, -r, 1.), (b + r, -r, w), (b + r, 0., 1.), (b + r, r, w), (b, r, 1.),
        (mid, r, 1.), (a, r, 1.), (a - r, r, w), (a - r, 0., 1.), (a - r, -r, w),
        (a, -r, 1.), (mid, -r, 1.), (b, -r, 1.),
    ];
    let length = (b - a) / (2. * r * w);
    let (u, end) = (2. + length, 4. + 2. * length);
    let knots = vec![0., 0., 0., 1., 1., 2., 2., u, u, u + 1., u + 1., u + 2., u + 2., end, end, end];
    let curve = BSpline::rational(
        2, knots, plan.iter().map(|&(x, y, _)| [x, y, FOOT]).collect(),
        plan.iter().map(|&(_, _, weight)| weight).collect(),
    )?;
    let profile = Profile {
        origin: [0., 0., FOOT], normal: [0., 0., 1.], names: Vec::new(),
        loops: vec![vec![ProfileEdge::Spline(curve.into())]],
    };
    let full = prism(&profile, 0., TOP - FOOT)?;
    Ok(kept(&full, [0.; 3], [0., 1., 0.], 0.)?)
}

pub fn build() -> Result<Brep, String> {
    let below = RIM_HEIGHT - (CROWN_RADIUS * CROWN_RADIUS - DISC_RADIUS * DISC_RADIUS).sqrt();
    let part = named(combined(&disc(below)?, &vane()?, Op::Union, 0.)?);
    let (x, y) = ((START + END) / 2., HALF_WIDTH);
    let z = below + (CROWN_RADIUS * CROWN_RADIUS - x * x - y * y).sqrt();
    let tol = tolerance(part.size());
    let fill = roll(&part, [x, y, z], ROUND, tol)?;
    let half = combined(&part, &fill.piece, Op::Union, 0.)?;
    let mirror = Rigid { r: [[1., 0., 0.], [0., -1., 0.], [0., 0., 1.]], t: [0.; 3] };
    // Gluing removes the two internal faces. Drop the edges only those faces used.
    glued(&half, &half.reflected(&mirror)?, tol)
        .map(Brep::compacted)
        .ok_or_else(|| "the halves share no section".into())
}
