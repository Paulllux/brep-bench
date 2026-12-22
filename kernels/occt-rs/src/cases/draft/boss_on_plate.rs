use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const HALF: f64 = 20.0;
const THICKNESS: f64 = 5.0;
const BOSS_RADIUS: f64 = 8.0;
const BOSS_HEIGHT: f64 = 12.0;
const DRAFT: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(-HALF, -HALF, 0.0), Pnt::new(HALF, HALF, THICKNESS))?;
    let boss = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, THICKNESS), Dir::DZ),
        BOSS_RADIUS,
        BOSS_HEIGHT,
    )?;
    let part = fuse(&plate, &boss)?;
    let side = face_through(&part, Pnt::new(BOSS_RADIUS, 0.0, THICKNESS + 0.5 * BOSS_HEIGHT))?;
    draft_faces(&part, &[side], DRAFT, Pnt::new(0.0, 0.0, THICKNESS), Dir::DZ)
}
