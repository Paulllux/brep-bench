use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

const HALF: f64 = 15.0;
const HEIGHT: f64 = 20.0;
const RADIUS: f64 = 6.0;
const DRAFT: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-HALF, -HALF, 0.0), Pnt::new(HALF, HALF, HEIGHT))?;
    let part = drilled(&block, 0.0, 0.0, RADIUS, -1.0, HEIGHT + 1.0)?;
    let wall = face_through(&part, Pnt::new(RADIUS, 0.0, 0.5 * HEIGHT))?;
    draft_faces(&part, &[wall], DRAFT, Pnt::new(0.0, 0.0, 0.0), Dir::DZ)
}
