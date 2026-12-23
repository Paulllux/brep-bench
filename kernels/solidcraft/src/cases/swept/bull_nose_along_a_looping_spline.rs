//! A block, the box from (−10, −10, −8) to (30, 25, 0), with a groove cut into its top by the
//! bull-nose mill of `bull-nose-along-line-arc-line`, its upright axis's foot run along the cubic
//! Bézier curve in the top face through (0, 0, 0), (30, 20, 0), (−10, 20, 0) and (20, 0, 0), which
//! crosses itself and turns tighter than the mill.
//!
//! Asked of solidcore-ops' sweep of a solid along a curve (`swept_volume_along_curve`), which
//! refuses it by name: it carries an upright mill along a level curve by sweeping its section
//! through its axis, square to the curve, and only where the curve neither turns tighter than the
//! mill nor comes back within its width, as this one does. Trimming the fold away is finding where
//! the mill cuts its own sweep, an envelope no layer has.
use super::bull_nose_along_line_arc_line::mill;
use crate::bench::cut;
use crate::Refusal;
use solidcore_ops::sweep::Curve;
use solidcore_ops::swept_volume::swept_volume_along_curve;
use solidcore_ops::{make_box, Body};

pub fn build() -> Result<Body, Refusal> {
    let block = make_box([-10.0, -10.0, -8.0], [40.0, 35.0, 8.0])?;
    let curve = Curve::Nurbs {
        degree: 3,
        points: vec![[0.0, 0.0, 0.0, 1.0], [30.0, 20.0, 0.0, 1.0], [-10.0, 20.0, 0.0, 1.0], [20.0, 0.0, 0.0, 1.0]],
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
    };
    cut(block, swept_volume_along_curve(&mill()?, &[curve])?)
}
