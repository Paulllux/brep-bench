//! A radius-5 cylinder with a radius-3 coaxial through-bore.
use crate::shared::{Refusal, Solid, cut, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let outer = zcyl(0.0, 0.0, 0.0, 5.0, 10.0)?;
    let inner = zcyl(0.0, 0.0, -1.0, 3.0, 12.0)?;
    cut(&outer, &inner)
}
