use crate::helpers::{box_axes, box_corners, common};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;

const HALF: f64 = 5.0;
const SLOPE: f64 = 1e-6;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_corners(
        Pnt::new(-HALF, -HALF, -2.0 * HALF),
        Pnt::new(HALF, HALF, 0.0),
    )?;
    // Half-space above z = y * SLOPE, normal (0, -SLOPE, 1), represented by an enclosing box.
    let normal = Dir::new(0.0, -SLOPE, 1.0)?;
    let along = gp::DX;
    let reach = 40.0;
    let ax0 = Ax2::new(gp::ORIGIN, normal, along)?;
    let shift = Vec3::from_dir(ax0.x_direction())
        .multiplied(-reach / 2.0)
        .added(&Vec3::from_dir(ax0.y_direction()).multiplied(-reach / 2.0));
    let corner = gp::ORIGIN.translated(&shift);
    let above = box_axes(Ax2::new(corner, normal, along)?, reach, reach, reach)?;
    common(&cube, &above)
}
