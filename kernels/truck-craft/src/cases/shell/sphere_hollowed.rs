//! A radius-5 ball hollowed to a radius-4 cavity with no opening.
use crate::shared::{Refusal, Solid, cut, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let outer = sphere([0.0, 0.0, 0.0], 5.0)?;
    let inner = sphere([0.0, 0.0, 0.0], 4.0)?;
    cut(&outer, &inner)
}
