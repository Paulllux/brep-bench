//! A torus about z with major radius 5 and tube radius 4.99.
use crate::shared::{Refusal, Solid, torus};

pub fn build() -> Result<Solid, Refusal> {
    torus([0.0, 0.0, 0.0], 5.0, 4.99)
}
