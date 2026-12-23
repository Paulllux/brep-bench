//! A radius-6, tube-2 torus hollowed to tube radius 1.5 with no opening.
use crate::shared::{Refusal, Solid, cut, torus};

pub fn build() -> Result<Solid, Refusal> {
    let outer = torus([0.0, 0.0, 0.0], 6.0, 2.0)?;
    let inner = torus([0.0, 0.0, 0.0], 6.0, 1.5)?;
    cut(&outer, &inner)
}
