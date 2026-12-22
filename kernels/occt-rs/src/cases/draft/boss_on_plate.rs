use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const HALF: f64 = 20.0;
const THICKNESS: f64 = 5.0;
const BOSS_RADIUS: f64 = 8.0;
const BOSS_HEIGHT: f64 = 12.0;
const DRAFT_DEG: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(
        Pnt::new(-HALF, -HALF, 0.0),
        Pnt::new(HALF, HALF, THICKNESS),
    )?;
    let top_radius = BOSS_RADIUS - BOSS_HEIGHT * DRAFT_DEG.to_radians().tan();
    let boss = cone(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, THICKNESS), D::Z, D::X),
        BOSS_RADIUS,
        top_radius,
        BOSS_HEIGHT,
    )?;
    fuse(&plate, &boss)
}
