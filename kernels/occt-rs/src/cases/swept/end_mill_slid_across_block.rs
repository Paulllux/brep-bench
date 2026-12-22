//! A slot cut by an end mill slid across a block.

use crate::helpers::{box_corners, cylinder};
use crate::sweep::{cut_all, plane, slid, SplitCut};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const MILL_FOOT: (f64, f64, f64) = (-5.0, 0.0, 7.0);
const RADIUS: f64 = 2.0;
const HEIGHT: f64 = 8.0;
const SLIDE: (f64, f64, f64) = (30.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let mill = cylinder(
        Ax2::from_pnt_d(Pnt::new(MILL_FOOT.0, MILL_FOOT.1, MILL_FOOT.2), D::Z),
        RADIUS,
        HEIGHT,
    )?;
    let swept = slid(
        &mill,
        SLIDE,
        &[SplitCut::from(plane(MILL_FOOT, (1.0, 0.0, 0.0))?)],
    )?;
    let block = box_corners(Pnt::new(0.0, -5.0, 0.0), Pnt::new(20.0, 5.0, 10.0))?;
    cut_all(&block, &swept)
}
