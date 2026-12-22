//! A small bar swung partway into a curved block.

use crate::helpers::box_corners;
use crate::sweep::{cut_all, flat_contacts_turned, ring_sector, turn, turned, SPAN};
use crate::Refusal;
use occt_gp::{Ax1, Pnt, D};
use occt_topo::Shape;

const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::from_d(D::Z);
    let raw = box_corners(Pnt::new(10.0, -0.5, -0.6), Pnt::new(11.0, 0.5, 0.6))?;
    let bar = turn(&raw, oz, START)?;
    let cuts = flat_contacts_turned(&bar, oz)?;
    let swept = turned(&bar, oz, STOP - START, &cuts, SPAN)?;
    cut_all(&ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?, &swept)
}
