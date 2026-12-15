//! The upper half of a torus of ring radius 10 and tube radius 4 about the z axis; then its flat face, the
//! ring in the plane z = 0, moved 2 out of the solid to z = -2, the torus running on to meet it.
use crate::bench::{block, common, p3, torus, v3, V3};
use crate::shared::edit::move_faces;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let ring = torus(k, p3(0.0, 0.0, 0.0), V3::z(), 10.0, 4.0)?;
    let above = block(k, p3(-20.0, -20.0, 0.0), p3(20.0, 20.0, 10.0))?;
    let half = common(k, ring, above)?;
    let flat = k.face_at(half, p3(0.0, -10.0, 0.0))?;
    move_faces(k, half, &[flat], v3(0.0, 0.0, -2.0))
}
