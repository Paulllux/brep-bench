//! A torus about the z axis with major radius 10 and tube radius 2.
use crate::shared::{Refusal, Solid, torus};

pub fn build() -> Result<Solid, Refusal> {
    torus([0.0, 0.0, 0.0], 10.0, 2.0)
}
