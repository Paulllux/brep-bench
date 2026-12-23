//! The 10 x 8 x 6 box shelled inward to a 0.001 wall, open at z = 6.
use crate::shared::{Refusal, Solid, block, find_face_id, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = block([0.0, 0.0, 0.0], [10.0, 8.0, 6.0])?;
    let top = find_face_id(&native, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z > 5.9)
    })?;
    shell_open(&native, &[top], 0.001)
}
