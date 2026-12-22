use crate::helpers::{box_corners, cut, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let ext = RADIUS + 5.0;
    let ball_z = MakeOneAxis::sphere_axes(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), RADIUS)
        .solid()?
        .into_shape();
    let behind_z = box_corners(Pnt::new(-ext, -ext, -ext), Pnt::new(ext, ext, 0.0))?;
    let half_z = cut(&ball_z, &behind_z)?;

    let ball_x = MakeOneAxis::sphere_axes(Ax2::from_pnt_dir(gp::ORIGIN, gp::DX), RADIUS)
        .solid()?
        .into_shape();
    let behind_x = box_corners(Pnt::new(-ext, -ext, -ext), Pnt::new(0.0, ext, ext))?;
    let half_x = cut(&ball_x, &behind_x)?;

    fuse(&half_z, &half_x)
}
