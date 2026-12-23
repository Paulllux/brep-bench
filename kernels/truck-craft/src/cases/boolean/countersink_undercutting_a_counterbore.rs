//! A counterbored disc with a countersunk hole undercutting the counterbore wall.
use crate::shared::{Refusal, Solid, cone_frustum_z, cut, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let disc = zcyl(0.0, 0.0, -20.0, 100.0, 40.0)?;
    let counterbore = zcyl(0.0, 0.0, 0.0, 60.0, 21.0)?;
    let hole = zcyl(59.9, 0.0, -15.0, 3.5, 15.0)?;
    let sink = cone_frustum_z(59.9, 0.0, -4.0, 0.0, 4.0, 4.0)?;
    let bored = cut(&disc, &counterbore)?;
    let drilled = cut(&bored, &hole)?;
    cut(&drilled, &sink)
}
