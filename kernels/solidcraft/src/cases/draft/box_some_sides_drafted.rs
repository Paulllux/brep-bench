//! The box from the origin to (`length`, `width`, `height`), the first `count` of its sides, in
//! the order front (y = 0), right (x = `length`), back (y = `width`), left (x = 0), drafted about
//! the neutral plane z = `neutral`, pull +z, until each makes `slope` degrees with the floor: a
//! draft of 90 − `slope` degrees, inward as they rise (outward past 90). Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`draft/box-four-sides`).
use crate::params::param;
use crate::shared::draft::{box_sides, draft_about_z};
use crate::Refusal;
use solidcore_ops::{make_box, Body};

pub fn build() -> Result<Body, Refusal> {
    let size = [param("length", 20.0), param("width", 12.0), param("height", 10.0)];
    let count = (param("count", 4.0).round() as usize).clamp(1, 4);
    let (neutral, draft) = (param("neutral", 0.0), 90.0 - param("slope", 85.0));
    let block = make_box([0.0, 0.0, 0.0], size)?;
    // box_sides gives them front, right, back, left
    draft_about_z(&block, &box_sides(size)[..count], neutral, [0.0, 0.0, 1.0], draft)?;
    Ok(block)
}
