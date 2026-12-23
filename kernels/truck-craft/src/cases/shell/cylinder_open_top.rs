//! A radius-5, height-10 cylinder shelled to wall 1, open at z = 10.
use crate::shared::{Refusal, Solid, find_face_id, shell_open, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let native = zcyl(0.0, 0.0, 0.0, 5.0, 10.0)?;
    let top = find_face_id(&native, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z > 9.9)
    })?;
    shell_open(&native, &[top], 1.0)
}
