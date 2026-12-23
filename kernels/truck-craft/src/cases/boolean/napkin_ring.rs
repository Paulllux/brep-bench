//! A radius-5 ball with a radius-3 coaxial hole through it along z.
use crate::shared::{Refusal, Solid, cut, sphere, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let ball = sphere([0.0, 0.0, 0.0], 5.0)?;
    let drill = zcyl(0.0, 0.0, -6.0, 3.0, 12.0)?;
    cut(&ball, &drill)
}
