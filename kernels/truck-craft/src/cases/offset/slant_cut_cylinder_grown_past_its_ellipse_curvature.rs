//! Stub for `offset/slant-cut-cylinder-grown-past-its-ellipse-curvature`: not implemented by the truck-craft 0.1.1 runner.
use crate::shared::{Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    Err(Refusal::unsupported("truck-craft 0.1.1: case not implemented by this runner"))
}
