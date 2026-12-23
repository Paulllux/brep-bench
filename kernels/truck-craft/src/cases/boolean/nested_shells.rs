//! Five balls nested in one another's hollows, three disjoint bodies.
use crate::shared::{Refusal, Solid, cut, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let outer = cut(
        &sphere([0.0, 0.0, 0.0], 10.0)?,
        &sphere([1.0, 0.0, 0.0], 8.0)?,
    )?;
    let middle = cut(
        &sphere([1.0, 1.0, 0.0], 6.0)?,
        &sphere([1.0, 1.0, 1.0], 4.0)?,
    )?;
    let inner = sphere([1.0, 1.5, 1.5], 2.0)?;
    let mut shells = outer.into_boundaries();
    shells.extend(middle.into_boundaries());
    shells.extend(inner.into_boundaries());
    Solid::try_new(shells)
        .map_err(|error| Refusal::new(format!("nested shells are invalid: {error}")))
}
