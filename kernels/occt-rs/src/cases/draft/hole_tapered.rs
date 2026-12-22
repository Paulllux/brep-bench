use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const HALF: f64 = 15.0;
const HEIGHT: f64 = 20.0;
const RADIUS: f64 = 6.0;
const DRAFT_DEG: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-HALF, -HALF, 0.0), Pnt::new(HALF, HALF, HEIGHT))?;
    let t = DRAFT_DEG.to_radians().tan();
    let r_bot = RADIUS - 1.0 * t;
    let r_top = RADIUS + (HEIGHT + 1.0) * t;
    let drill = cone(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, -1.0), D::Z, D::X),
        r_bot,
        r_top,
        HEIGHT + 2.0,
    )?;
    cut(&block, &drill)
}
