//! A solid ball of radius 5 centered on the origin.
use crate::shared::{Refusal, Solid, sphere};

pub fn build() -> Result<Solid, Refusal> {
    sphere([0.0, 0.0, 0.0], 5.0)
}
