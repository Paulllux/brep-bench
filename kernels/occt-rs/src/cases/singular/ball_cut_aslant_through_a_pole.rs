use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    // Plane x + z = 5 through the pole (0, 0, 5), normal (1, 0, 1); cut away x + z > 5.
    let normal = Dir::new(1.0, 0.0, 1.0)?;
    let along = Dir::new(1.0, 0.0, -1.0)?;
    let reach = 6.0 * RADIUS;
    let shift = Vec3::from_dir(&along)
        .multiplied(-reach / 2.0)
        .added(&Vec3::new(0.0, -reach / 2.0, 0.0));
    let corner = Pnt::new(0.0, 0.0, RADIUS).translated(&shift);
    let beyond = box_axes(Ax2::new(corner, normal, along)?, reach, reach, reach)?;
    cut(&ball, &beyond)
}
