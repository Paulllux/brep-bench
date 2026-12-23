//! A stepped shaft: radius-5 lower cylinder united with a radius-3 upper cylinder.
use crate::shared::{Refusal, Solid, union, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let lower = zcyl(0.0, 0.0, 0.0, 5.0, 10.0)?;
    let upper = zcyl(0.0, 0.0, 10.0, 3.0, 10.0)?;
    union(&lower, &upper)
}
