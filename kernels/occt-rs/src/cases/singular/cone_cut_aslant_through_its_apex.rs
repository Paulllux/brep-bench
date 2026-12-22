use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let cone_shape = MakeOneAxis::cone(RADIUS, 0.0, HEIGHT)?.solid()?.into_shape();
    // Plane 4x + z = 10 through the apex (0, 0, 10), normal (4, 0, 1); cut away 4x + z > 10.
    let normal = Dir::new(4.0, 0.0, 1.0)?;
    let along = Dir::new(1.0, 0.0, -4.0)?;
    let reach = 6.0 * HEIGHT;
    let shift = Vec3::from_dir(&along)
        .multiplied(-reach / 2.0)
        .added(&Vec3::new(0.0, -reach / 2.0, 0.0));
    let corner = Pnt::new(0.0, 0.0, HEIGHT).translated(&shift);
    let beyond = box_axes(Ax2::new(corner, normal, along)?, reach, reach, reach)?;
    cut(&cone_shape, &beyond)
}
