//! A helical groove milled by a drum screwed across a ring sector.

use crate::helpers::cylinder;
use crate::sweep::{cut_all, plane, ring_sector, screw, screwed, SplitCut};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const AXIS_X: f64 = 10.0;
const AXIS_Y: f64 = 0.0;
const RADIUS: f64 = 1.0;
const LOW: f64 = -0.5;
const HIGH: f64 = 0.5;
const LEAD: f64 = 0.5;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

pub fn build() -> Result<Shape, Refusal> {
    let drum = cylinder(
        Ax2::from_pnt_d(Pnt::new(AXIS_X, AXIS_Y, LOW), D::Z),
        RADIUS,
        HIGH - LOW,
    )?;
    let tool = screw(&drum, LEAD, START)?;
    let through_axes = screw(&plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?, LEAD, START)?;
    let block = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    cut_all(
        &block,
        &screwed(&tool, LEAD, START, STOP, &[SplitCut::from(through_axes)])?,
    )
}
