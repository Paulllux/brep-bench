//! Two disjoint radius-3, tube-1/2 tori linked through each other.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{Refusal, Solid, rotated, torus, translated};

pub fn build() -> Result<Solid, Refusal> {
    let first = torus([0.0, 0.0, 0.0], 3.0, 0.5)?;
    let upright = torus([0.0, 0.0, 0.0], 3.0, 0.5)?;
    let turned = rotated(&upright, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], FRAC_PI_2)?;
    let second = translated(&turned, [3.0, 0.0, 0.0]);
    let mut shells = first.into_boundaries();
    shells.extend(second.into_boundaries());
    Solid::try_new(shells)
        .map_err(|error| Refusal::new(format!("linked tori are invalid: {error}")))
}
