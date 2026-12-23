//! Stub for `draft/t-block-sides-drafted-until-its-bar-and-stem-close`: not implemented by the truck-craft 0.1.1 runner.
use crate::shared::{Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    Err(Refusal::unsupported("truck-craft 0.1.1: case not implemented by this runner"))
}
