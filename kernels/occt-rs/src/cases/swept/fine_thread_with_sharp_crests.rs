//! A thread so fine its crests are sharp.

use crate::helpers::{box_corners, common, cylinder, cylinder_z};
use crate::sweep::{cut_all, flat_contacts_screwed, screw, screwed_opts, REACH};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const LEAD: f64 = 1.0;
const START: f64 = -180.0;
const STOP: f64 = 7380.0;
const BAR_REACH: f64 = 5.01;

pub fn build() -> Result<Shape, Refusal> {
    let bar = box_corners(Pnt::new(4.5, -8.0, -0.45), Pnt::new(12.0, 8.0, 0.45))?;
    let within = cylinder(
        Ax2::from_pnt_d(Pnt::new(0.0, 0.0, -10.0), D::Z),
        BAR_REACH,
        20.0,
    )?;
    let near = common(&bar, &within)?;
    let tool = screw(&near, LEAD, START)?;
    let cuts = flat_contacts_screwed(&tool, LEAD, REACH)?;
    let pieces = screwed_opts(&tool, LEAD, START, STOP, &cuts, Some(270.0), true)?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    cut_all(&rod, &pieces)
}
