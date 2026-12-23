//! A block, the box from (−6, −6, −8) to (36, 26, 0), with a groove cut into its top face by a ball
//! of radius 3 whose centre runs along the cubic Bézier curve in the top face through the control
//! points (0, 0, 0), (10, 0, 0), (20, 20, 0) and (30, 20, 0).
//!
//! Built with solidcore-ops' sweep of a solid along a curve (`swept_volume_along_curve`): the block
//! less everything the ball passes through as its centre runs along the Bézier curve.
use crate::bench::cut;
use crate::Refusal;
use solidcore_ops::sweep::Curve;
use solidcore_ops::swept_volume::swept_volume_along_curve;
use solidcore_ops::{make_box, make_sphere, Body};

pub fn build() -> Result<Body, Refusal> {
    let block = make_box([-6.0, -6.0, -8.0], [42.0, 32.0, 8.0])?;
    let ball = make_sphere([0.0; 3], 3.0)?;
    let curve = Curve::Nurbs {
        degree: 3,
        points: vec![[0.0, 0.0, 0.0, 1.0], [10.0, 0.0, 0.0, 1.0], [20.0, 20.0, 0.0, 1.0], [30.0, 20.0, 0.0, 1.0]],
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
    };
    cut(block, swept_volume_along_curve(&ball, &[curve])?)
}
