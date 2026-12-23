//! A horn torus about z with major and tube radius both 5.
use crate::shared::{Refusal, Solid, torus};

pub fn build() -> Result<Solid, Refusal> {
    torus([0.0, 0.0, 0.0], 5.0, 5.0)
}
