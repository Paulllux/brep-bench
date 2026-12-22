//! A rod threaded at a lead that grows along it.

use crate::helpers::{box_corners, common, cylinder, cylinder_z};
use crate::sweep::{cut_all, flat_contacts_screwed, moved, threaded, threaded_motion, REACH};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const LEAD: f64 = 6.0;
const GROWTH: f64 = 0.3;
const START: f64 = -90.0;
const STOP: f64 = 1260.0;
const TOOL_REACH: f64 = 6.0;

pub fn build() -> Result<Shape, Refusal> {
    let bar = box_corners(Pnt::new(4.0, -8.0, -1.0), Pnt::new(12.0, 8.0, 1.0))?;
    let within = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, -10.0), D::Z, D::X),
        TOOL_REACH,
        20.0,
    )?;
    let near = common(&bar, &within)?;
    let tool = moved(&near, &threaded_motion(LEAD, GROWTH, 0.0, START))?;
    let cuts = flat_contacts_screwed(&tool, LEAD, REACH)?;
    let pieces = threaded(&tool, LEAD, START, STOP, &cuts, GROWTH, None, true)?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    cut_all(&rod, &pieces)
}
