//! A solid cylinder of radius 5 and height 10 on the z axis.
use crate::shared::{Refusal, Solid, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    zcyl(0.0, 0.0, 0.0, 5.0, 10.0)
}
