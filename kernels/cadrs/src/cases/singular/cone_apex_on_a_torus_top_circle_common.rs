//! A solid torus about the z axis, of radius 30 to the middle of its tube and 10 across the tube,
//! and a solid cone on the line x = 0, z = 10, its base of radius 10 on the plane y = 10 and its
//! apex at (0, 30, 10), on the torus's top circle: the solid common to both.
//! The torus is cadrs's torus primitive, its seam in the plane x = 0 on the side y > 0, the
//! meridian through the apex; the cone cadrs's cone primitive, its seam the ruling on its side
//! toward −z, its lowest, from (0, 10, 0) to the apex (the case places neither seam).
use crate::bench::{common, cone, p3, torus, v3, V3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let ring = torus(k, p3(0.0, 0.0, 0.0), V3::z(), 30.0, 10.0)?;
    let spike = cone(k, p3(0.0, 10.0, 10.0), v3(0.0, 1.0, 0.0), 10.0, 0.0, 20.0)?;
    common(k, ring, spike)
}
