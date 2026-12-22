use crate::helpers::{box_corners, cut, fuse, torus};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const MAJOR: f64 = 10.0;
const MINOR: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let ext = MAJOR + MINOR + 7.0;
    let torus_z = torus(Ax2::new(gp::ORIGIN, gp::DZ, gp::DX)?, MAJOR, MINOR)?;
    let behind_z = box_corners(Pnt::new(-ext, -ext, -ext), Pnt::new(ext, ext, 0.0))?;
    let half_z = cut(&torus_z, &behind_z)?;

    let torus_x = torus(Ax2::new(gp::ORIGIN, gp::DZ, gp::DY)?, MAJOR, MINOR)?;
    let behind_x = box_corners(Pnt::new(-ext, -ext, -ext), Pnt::new(0.0, ext, ext))?;
    let half_x = cut(&torus_x, &behind_x)?;

    fuse(&half_z, &half_x)
}
