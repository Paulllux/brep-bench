//! The torus about the z axis of major radius 30 and minor radius 10, and the cone on the line
//! x = 0, z = 10, its base of radius 10 at y = 10 and its apex at (0, 30, 10), on the torus's top
//! circle: the solid common to both. (The kernel puts the cone's seam, for an axis along +y, on
//! its lowest line, toward −z; the torus's seams are its outer equator and the tube's circle on
//! the side toward +y.)
use crate::solids::boolean::common;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cone_brep, make_torus_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let ring = make_torus_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 30.0, 10.0)?;
    let cone = make_cone_brep(p(0.0, 10.0, 10.0), p(0.0, 1.0, 0.0), 10.0, 0.0, 20.0)?;
    Ok(common(&ring, &cone)?)
}
