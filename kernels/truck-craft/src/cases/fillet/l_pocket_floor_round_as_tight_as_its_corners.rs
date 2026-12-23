//! Stub for `fillet/l-pocket-floor-round-as-tight-as-its-corners`: not implemented by the truck-craft 0.1.1 runner.
use crate::shared::{Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    Err(Refusal::unsupported("truck-craft 0.1.1: case not implemented by this runner"))
}
