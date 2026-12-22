use crate::helpers::{box_axes, box_corners, common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let slope = 30.0_f64.to_radians();
    let cyl = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ),
        RADIUS,
        11.0,
    )?;
    let above_base = box_corners(Pnt::new(-10.0, -10.0, 0.0), Pnt::new(10.0, 10.0, 15.0))?;

    // Box whose w = 0 face lies on z = x tan 30° and extends into z <= x tan 30°.
    let n = Dir::new(slope.sin(), 0.0, -slope.cos())?;
    let vx = Dir::new(slope.cos(), 0.0, slope.sin())?;
    let origin = Pnt::new(-20.0 * slope.cos(), 20.0, -20.0 * slope.sin());
    let below_top = box_axes(Ax2::new(origin, n, vx)?, 40.0, 40.0, 40.0)?;

    let step = common(&cyl, &above_base)?;
    common(&step, &below_top)
}
