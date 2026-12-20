//! The Meissner body of `boolean/meissner-body-round-a-corner` grown outward by 1: its offset by
//! 1 with arc joins. (kentron's offset joins the faces at every edge with its rolling-ball fillet,
//! which declines an edge whose two faces are tangent, as the lemons and the spheres are.)
use crate::shared::boolean::meissner;
use crate::Refusal;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let body = meissner(m, &[(0, 1), (0, 2), (0, 3)])?;
    Ok(offset::shape(m, body, 1.0, Join::Arc)?)
}
