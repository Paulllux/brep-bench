use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let length = param_f64("length", 20.0);
    let width = param_f64("width", 12.0);
    let height = param_f64("height", 10.0);
    let neutral = param_f64("neutral", 0.0);
    let draft = 90.0 - param_f64("slope", 85.0);

    let bx = box_from_origin(length, width, height)?;
    let sides = box_sides(&bx, (0.0, 0.0, 0.0), (length, width, height), 0.0)?;
    draft_faces(&bx, &sides, draft, Pnt::new(0.0, 0.0, neutral), Dir::DZ)
}
