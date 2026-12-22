use crate::helpers::{box_axes, cut, torus};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Vec3};
use occt_topo::Shape;

const MAJOR_RADIUS: f64 = 5.0;
const MINOR_RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let frame = Ax2::new(gp::ORIGIN, gp::DZ, gp::DY)?;
    let t = torus(frame, MAJOR_RADIUS, MINOR_RADIUS)?;
    // Cut away everything above 3x - 4z = 0, i.e., on the side of normal (-3, 0, 4).
    let normal = Dir::new(-3.0, 0.0, 4.0)?;
    let along = Dir::new(4.0, 0.0, 3.0)?;
    let reach = 30.0;
    let ax0 = Ax2::new(gp::ORIGIN, normal, along)?;
    let shift = Vec3::from_dir(ax0.x_direction())
        .multiplied(-reach / 2.0)
        .added(&Vec3::from_dir(ax0.y_direction()).multiplied(-reach / 2.0));
    let corner = gp::ORIGIN.translated(&shift);
    let above = box_axes(Ax2::new(corner, normal, along)?, reach, reach, reach)?;
    cut(&t, &above)
}
