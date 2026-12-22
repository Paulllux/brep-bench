//! A slot swung by a pin lying along a radius.

use crate::helpers::cylinder;
use crate::sweep::{cut_all, plane, ring_sector, spherize_revolved, turn, turned, SplitCut};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_topo::Shape;

const RADIUS: f64 = 0.5;
const NEAR: f64 = 6.0;
const FAR: f64 = 11.0;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

pub fn build() -> Result<Shape, Refusal> {
    let pin = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(NEAR, 0.0, 0.0), D::X, D::Y),
        RADIUS,
        FAR - NEAR,
    )?;
    let tool = turn(&pin, gp::OZ, START)?;
    let through_axes = turn(&plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?, gp::OZ, START)?;
    let swept = turned(
        &tool,
        gp::OZ,
        STOP - START,
        &[SplitCut::from(through_axes)],
        STOP - START,
    )?;
    let cut = cut_all(&ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?, &swept)?;
    spherize_revolved(&cut)
}
