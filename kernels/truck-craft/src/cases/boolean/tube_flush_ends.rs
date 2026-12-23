//! A radius-5 cylinder bored by a radius-3 cylinder with flush end planes.
use crate::shared::{Refusal, Solid, cut, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let outer = zcyl(0.0, 0.0, 0.0, 5.0, 10.0)?;
    let inner = zcyl(0.0, 0.0, 0.0, 3.0, 10.0)?;
    cut(&outer, &inner)
}
