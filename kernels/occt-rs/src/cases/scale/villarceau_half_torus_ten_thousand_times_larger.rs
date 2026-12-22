use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Vec3, D};
use occt_topo::Shape;

const MAJOR_RADIUS: f64 = 50_000.0;
const MINOR_RADIUS: f64 = 30_000.0;
const REACH: f64 = 400_000.0;

pub fn build() -> Result<Shape, Refusal> {
    let frame = Ax2::from_pnt_d_d(gp::ORIGIN, D::Z, D::Y);
    let tor = torus(frame, MAJOR_RADIUS, MINOR_RADIUS)?;

    // Half-space above 3x - 4z = 0 (side of normal (-3, 0, 4)), large enough to cover the torus.
    let n = Dir::new(-3.0, 0.0, 4.0)?;
    let along = Dir::DY;
    let across = Vec3::from_dir(&n).crossed(&Vec3::from_dir(&along));
    let shift = Vec3::from_dir(&along)
        .multiplied(-REACH / 2.0)
        .added(&across.multiplied(-REACH / 2.0));
    let corner = gp::ORIGIN.translated(&shift);
    let above = box_axes(Ax2::new(corner, n, along)?, REACH, REACH, REACH)?;
    cut(&tor, &above)
}
