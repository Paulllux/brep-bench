//! A radius-3 pipe along a right-angled path, its corner filled by a quarter ball.
use crate::shared::{Refusal, Solid, cylinder, sphere, union};

pub fn build() -> Result<Solid, Refusal> {
    let run_x = cylinder([-30.0, 0.0, 0.0], [1.0, 0.0, 0.0], 3.0, 30.0)?;
    let run_y = cylinder([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 30.0)?;
    let joint = sphere([0.0, 0.0, 0.0], 3.0)?;
    let first = union(&run_x, &joint)?;
    union(&first, &run_y)
}
