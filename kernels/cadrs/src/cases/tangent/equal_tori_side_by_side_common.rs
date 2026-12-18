//! Two solid tori, each of radius 10 to the middle of its tube and 2 across the tube, lying side
//! by side in the plane z = 0 with their axes upright, one about the z axis and the other about
//! the line x = 6, y = 0: the solid common to both. Both touch the planes z = ±2 along circles
//! that cross at (3, ±√91, ±2), where the two surfaces are tangent.
//! Each torus is cadrs's torus primitive, its seam (where its tube is turned from) in the plane
//! through its axis square to x, on the side toward +y, through (0, 10, 0) and (6, 10, 0), and
//! its tube's seam its outer equator: both off the points (3, ±√91, ±2) the case is about.
use crate::bench::{common, p3, torus, V3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let first = torus(k, p3(0.0, 0.0, 0.0), V3::z(), 10.0, 2.0)?;
    let second = torus(k, p3(6.0, 0.0, 0.0), V3::z(), 10.0, 2.0)?;
    common(k, first, second)
}
