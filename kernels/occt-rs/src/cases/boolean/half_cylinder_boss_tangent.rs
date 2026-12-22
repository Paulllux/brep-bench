use crate::helpers::{box_from_origin, cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const SIDE: f64 = 10.0;
const BOSS_RADIUS: f64 = 5.0;
const BOSS_HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let boss = cylinder(
        Ax2::from_pnt_dir(Pnt::new(10.0, 5.0, 0.0), gp::DZ),
        BOSS_RADIUS,
        BOSS_HEIGHT,
    )?;
    fuse(&cube, &boss)
}
