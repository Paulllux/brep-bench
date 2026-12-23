//! The 10 x 8 x 6 box shelled to wall 1, open at both z = 0 and z = 6.
use crate::shared::{Refusal, Solid, block, collect_face_ids, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = block([0.0, 0.0, 0.0], [10.0, 8.0, 6.0])?;
    let open = collect_face_ids(&native, |face| {
        face.vertex_iter().all(|vertex| {
            let z = vertex.point().z;
            z > 5.9 || z < 0.1
        })
    })?;
    shell_open(&native, &open, 1.0)
}
