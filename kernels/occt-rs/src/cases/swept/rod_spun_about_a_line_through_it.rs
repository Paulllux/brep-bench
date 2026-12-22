//! A rod spun partway about a line through it.

use crate::helpers::cylinder;
use crate::sweep::{plane, spherize_revolved, turned, united, SplitCut, SPAN};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_topo::Shape;

const RADIUS: f64 = 0.5;
const NEAR: f64 = -3.0;
const FAR: f64 = 5.0;
const TURN: f64 = 120.0;

pub fn build() -> Result<Shape, Refusal> {
    let rod = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(NEAR, 0.0, 0.0), D::X, D::Y),
        RADIUS,
        FAR - NEAR,
    )?;
    let cuts = [
        SplitCut::from(plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?),
        SplitCut::from(plane((0.0, 0.0, 0.0), (1.0, 0.0, 0.0))?),
    ];
    let res = united(&turned(&rod, gp::OZ, TURN, &cuts, SPAN)?)?;
    spherize_revolved(&res)
}
