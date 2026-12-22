//! A cone spun about a line that crosses it aslant, ten times larger.

use crate::helpers::cone;
use crate::sweep::{plane_reach, spherize_revolved, turn, turned, united, SplitCut, SPAN};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt, D};
use occt_topo::Shape;

const POINT: f64 = -20.0;
const BASE: f64 = 50.0;
const TURN: f64 = 150.0;
const REACH: f64 = 100.0;

pub fn build() -> Result<Shape, Refusal> {
    let tilt = 30.0_f64.to_radians();
    let half_angle = 25.0_f64.to_radians();
    let w = (tilt.cos(), 0.0, tilt.sin());
    let w_dir = Dir::new(w.0, w.1, w.2)?;
    let apex = Pnt::new(POINT * w.0, POINT * w.1, POINT * w.2);
    let cone_shape = turn(
        &cone(
            Ax2::from_pnt_dir(apex, w_dir),
            0.0,
            (BASE - POINT) * half_angle.tan(),
            BASE - POINT,
        )?,
        Ax1::new(apex, w_dir),
        37.0,
    )?;
    let circle = POINT * half_angle.sin().powi(2);
    let cuts = [
        SplitCut::from(plane_reach((0.0, 0.0, 0.0), (0.0, 1.0, 0.0), REACH)?),
        SplitCut::from(plane_reach(
            (circle * w.0, circle * w.1, circle * w.2),
            w,
            REACH,
        )?),
        SplitCut::from(plane_reach((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), REACH)?),
    ];
    let res = united(&turned(&cone_shape, Ax1::from_d(D::Z), TURN, &cuts, SPAN)?)?;
    spherize_revolved(&res)
}
