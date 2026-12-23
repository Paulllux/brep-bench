//! Stub for `shell/bored-frustum-sealed-below-its-opening-at-three-point-one-times-the-size`: not implemented by the truck-craft 0.1.1 runner.
use crate::shared::{Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    Err(Refusal::unsupported("truck-craft 0.1.1: case not implemented by this runner"))
}
