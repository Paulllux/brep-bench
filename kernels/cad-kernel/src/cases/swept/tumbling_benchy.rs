//! The solid #3DBenchy fills as it tumbles: about the lines through o = (0, 0, 15) parallel to x,
//! y and z it turns by 360°·t, 180°·t and 90°·t in that order, and is then slid so that o is at
//! c(t), the cubic Bézier curve over (0, 0, 15), (80, 0, 15), (120, 80, 75) and (200, 80, 75), as
//! t runs from 0 to 1. A challenge: the boat is the one `integration/benchy` builds, by the same
//! code.
//!
//! The motion is no constant twist and no path of slides and turns, so the sweep takes the
//! kernel's road for any other rigid motion (`Trajectory::General`, K2), which reads its tool as a
//! convex solid of revolution: the boat, of planes, extrusions and B-spline surfaces, is refused
//! there, as the tumbling cube is.
use super::super::integration::benchy;
use cad_kernel::geom::tolerance;
use cad_kernel::swept::closed::closed;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Motion, Path, Trajectory};
use cad_kernel::KernelError;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

/// The pivot, which the boat carries.
const PIVOT: [f64; 3] = [0., 0., 15.];
/// The Bézier curve's control points.
const CURVE: [[f64; 3]; 4] = [[0., 0., 15.], [80., 0., 15.], [120., 80., 75.], [200., 80., 75.]];

/// The tumble: the pivot taken to the origin, the three turns about the axes there, and the pivot
/// carried to the curve's point.
#[derive(Debug)]
struct Tumble;

impl Path for Tumble {
    fn at(&self, t: f64) -> Result<Motion, KernelError> {
        let s = 1. - t;
        let basis = [s * s * s, 3. * s * s * t, 3. * s * t * t, t * t * t];
        let rate = [-3. * s * s, 3. * s * (s - 2. * t), 3. * t * (2. * s - t), 3. * t * t];
        let sum = |w: [f64; 4]| -> [f64; 3] {
            std::array::from_fn(|i| (0..4).map(|k| w[k] * CURVE[k][i]).sum())
        };
        let turn = |axis: [f64; 3], speed: f64| Motion::rotation(axis, speed * t, speed)
            .map_err(|e| KernelError::failed(format!("the tumble's turn at {t}: {e:?}")));
        let slide = |to: [f64; 3], velocity: [f64; 3]| Motion::translation(to, velocity)
            .map_err(|e| KernelError::failed(format!("the tumble's slide at {t}: {e:?}")));
        Ok(slide(PIVOT.map(|x| -x), [0.; 3])?
            .then(turn([1., 0., 0.], TAU)?)
            .then(turn([0., 1., 0.], PI)?)
            .then(turn([0., 0., 1.], FRAC_PI_2)?)
            .then(slide(sum(basis), sum(rate))?))
    }
}

pub fn build() -> Result<Brep, String> {
    let boat = benchy::build()?;
    let path = Trajectory::General(Arc::new(Tumble));
    closed(&boat, &path, [0., 1.], boat.size(), tolerance(boat.size()))
        .map_err(|why| format!("the boat's sweep not built: {why:?}"))
}
