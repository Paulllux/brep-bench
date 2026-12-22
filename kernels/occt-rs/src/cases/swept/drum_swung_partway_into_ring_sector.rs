//! A drum swung partway into a curved block.

use crate::helpers::cylinder;
use crate::sweep::{cut_all, plane, ring_sector, turn, turned, SplitCut, SPAN};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Pnt, D};
use occt_topo::Shape;

const DRUM_X: f64 = 10.0;
const DRUM_Y: f64 = 0.0;
const DRUM_RADIUS: f64 = 1.0;
const DRUM_LOW: f64 = -0.5;
const DRUM_HIGH: f64 = 0.5;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::from_d(D::Z);
    let drum = cylinder(
        Ax2::from_pnt_d(Pnt::new(DRUM_X, DRUM_Y, DRUM_LOW), D::Z),
        DRUM_RADIUS,
        DRUM_HIGH - DRUM_LOW,
    )?;
    let tool = turn(&drum, oz, START)?;
    let through_axes = turn(&plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?, oz, START)?;
    let swept = turned(&tool, oz, STOP - START, &[SplitCut::from(through_axes)], SPAN)?;
    cut_all(&ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?, &swept)
}
