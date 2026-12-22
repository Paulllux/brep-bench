use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const CENTRE: (f64, f64, f64) = (600_000.0, -800_000.0, 0.0);
const RADIUS: f64 = 3.0;
const HALF_LENGTH: f64 = 10.0;

fn cyl_along(dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    let u = Dir::new(dx, dy, dz)?;
    let base = Pnt::new(
        CENTRE.0 - HALF_LENGTH * u.x(),
        CENTRE.1 - HALF_LENGTH * u.y(),
        CENTRE.2 - HALF_LENGTH * u.z(),
    );
    cylinder(Ax2::from_pnt_dir(base, u), RADIUS, 2.0 * HALF_LENGTH)
}

pub fn build() -> Result<Shape, Refusal> {
    let c1 = cyl_along(2.0, 3.0, 6.0)?;
    let c2 = cyl_along(3.0, -6.0, 2.0)?;
    common(&c1, &c2)
}
