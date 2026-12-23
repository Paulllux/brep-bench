//! A truncated cone on the z axis from z = 0 (radius 5) to z = 6 (radius 2).
use crate::shared::{cone_frustum_z, Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    cone_frustum_z(0.0, 0.0, 0.0, 5.0, 2.0, 6.0)
}
