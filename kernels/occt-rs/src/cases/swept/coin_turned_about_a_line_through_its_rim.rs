//! A disc turned about an upright line through its rim.

use crate::helpers::cylinder;
use crate::sweep::{plane, turned, united, SplitCut, SPAN};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Pnt, D};
use occt_topo::Shape;

const CENTRE: (f64, f64, f64) = (2.0, 0.0, 0.0);
const RADIUS: f64 = 2.0;
const THICK: f64 = 0.5;
const TURN: f64 = 90.0;

pub fn build() -> Result<Shape, Refusal> {
    let coin = cylinder(
        Ax2::from_pnt_d(Pnt::new(CENTRE.0, CENTRE.1, CENTRE.2), D::Y),
        RADIUS,
        THICK,
    )?;
    let cuts = [SplitCut::from(plane(CENTRE, (1.0, 0.0, 0.0))?)];
    let swept = turned(&coin, Ax1::from_d(D::Z), TURN, &cuts, SPAN)?;
    united(&swept)
}
