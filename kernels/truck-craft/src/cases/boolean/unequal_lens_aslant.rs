//! The common lens of two unequal balls whose center line is off every axis.
use crate::shared::{Refusal, Solid, common, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let first = sphere([0.0, 0.0, 0.0], 5.511)?;
    let second = sphere([4.231, 3.467, 2.653], 3.317)?;
    common(&first, &second)
}
