//! A V bit engraving a line that stops inside a block.

use crate::helpers::{box_corners, cone};
use crate::sweep::{cut_all, plane, slid, SplitCut};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const POINT: (f64, f64, f64) = (5.0, 0.0, -2.0);
const TOP: f64 = 3.0;
const HALF_ANGLE: f64 = 45.0;
const SLIDE: (f64, f64, f64) = (15.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let height = TOP - POINT.2;
    let bit = cone(
        Ax2::from_pnt_d_d(Pnt::new(POINT.0, POINT.1, POINT.2), D::Z, D::X),
        0.0,
        height * HALF_ANGLE.to_radians().tan(),
        height,
    )?;
    let swept = slid(&bit, SLIDE, &[SplitCut::from(plane(POINT, (1.0, 0.0, 0.0))?)])?;
    let block = box_corners(Pnt::new(0.0, -10.0, -10.0), Pnt::new(30.0, 10.0, 0.0))?;
    cut_all(&block, &swept)
}
