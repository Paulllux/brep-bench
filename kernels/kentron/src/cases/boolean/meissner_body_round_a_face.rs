//! A Meissner body of width 10 with the three edges of the face ABC (AB, BC, CA) rounded: the
//! construction of `boolean/meissner-body-round-a-corner` on another three edges.
use crate::shared::boolean::meissner;
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    meissner(m, &[(0, 1), (1, 2), (2, 0)])
}
