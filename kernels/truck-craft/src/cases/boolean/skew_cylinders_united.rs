//! Two equal radius-7.5 cylinders crossing askew, united.
use crate::shared::{Refusal, Solid, cylinder, union, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let upright = zcyl(0.0, 0.0, -15.0, 7.5, 30.0)?;
    let askew = cylinder([-10.0, -8.0, 5.0], [6.0, 3.0, -1.0], 7.5, 30.0)?;
    union(&upright, &askew)
}
