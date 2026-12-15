//! The upper half of a torus of ring radius 10 and tube radius 4 about the z axis; then its flat face, the
//! ring in the plane z = 0, moved 2 out of the solid to z = -2, the torus running on to meet it.
use crate::solids::boolean::common;
use crate::solids::p;
use crate::solids::shell::face_at;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_torus_brep, move_faces, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let ring = make_torus_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 10.0, 4.0)?;
    let half = common(&ring, &make_box_brep(p(-20.0, -20.0, 0.0), 40.0, 40.0, 10.0)?)?;
    let flat = face_at(&half, p(0.0, -10.0, 0.0))?;
    Ok(move_faces(&half, &[flat], p(0.0, 0.0, -2.0))?)
}
