//! A radius-20 ball pierced off center by a radius-6 hole parallel to y.
use crate::shared::{Refusal, Solid, cut, cylinder, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let ball = sphere([0.0, 0.0, 0.0], 20.0)?;
    let drill = cylinder([5.0, -25.0, 0.0], [0.0, 1.0, 0.0], 6.0, 50.0)?;
    cut(&ball, &drill)
}
