//! Stub for `swept/end-mill-turned-about-a-line-through-its-end`: not implemented by the truck-craft 0.1.1 runner.
use crate::shared::{Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    Err(Refusal::unsupported("truck-craft 0.1.1: case not implemented by this runner"))
}
