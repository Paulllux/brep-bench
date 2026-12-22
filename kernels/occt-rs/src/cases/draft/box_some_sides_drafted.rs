use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let length = param_f64("length", 20.0);
    let width = param_f64("width", 12.0);
    let height = param_f64("height", 10.0);
    let count = param_f64("count", 4.0).round().clamp(0.0, 4.0) as usize;
    let neutral = param_f64("neutral", 0.0);
    let draft = 90.0 - param_f64("slope", 85.0);

    let bx = box_from_origin(length, width, height)?;
    let middles = [
        Pnt::new(0.5 * length, 0.0, 0.5 * height),
        Pnt::new(length, 0.5 * width, 0.5 * height),
        Pnt::new(0.5 * length, width, 0.5 * height),
        Pnt::new(0.0, 0.5 * width, 0.5 * height),
    ];
    let mut sides = Vec::with_capacity(count);
    for &p in &middles[..count] {
        sides.push(face_through(&bx, p)?);
    }
    draft_faces(&bx, &sides, draft, Pnt::new(0.0, 0.0, neutral), Dir::DZ)
}
