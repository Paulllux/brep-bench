//! A pocket cut by an end mill turned about a line through its flat end.

use crate::helpers::{box_corners, cylinder};
use crate::sweep::{cut_all, plane, turned, unified, SplitCut, SPAN};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Pnt, D};
use occt_topo::Shape;

const FOOT: (f64, f64, f64) = (1.5, 0.0, -2.0);
const RADIUS: f64 = 3.0;
const HEIGHT: f64 = 6.0;
const TURN: f64 = 120.0;

pub fn build() -> Result<Shape, Refusal> {
    let mill = cylinder(
        Ax2::from_pnt_d(Pnt::new(FOOT.0, FOOT.1, FOOT.2), D::Z),
        RADIUS,
        HEIGHT,
    )?;
    let cuts = [SplitCut::from(plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?)];
    let swept = turned(&mill, Ax1::from_d(D::Z), TURN, &cuts, SPAN)?;
    let block = box_corners(Pnt::new(-10.0, -10.0, -5.0), Pnt::new(10.0, 10.0, 0.0))?;
    let pocketed = cut_all(&block, &swept)?;
    Ok(unified(&pocketed))
}
