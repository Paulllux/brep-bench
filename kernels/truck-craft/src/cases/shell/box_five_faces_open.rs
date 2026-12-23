//! The 10 x 8 x 6 box shelled to wall 1, open at all faces except the bottom.
use crate::shared::{Refusal, Solid, block, collect_face_ids, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = block([0.0, 0.0, 0.0], [10.0, 8.0, 6.0])?;
    let open = collect_face_ids(&native, |face| {
        !face.vertex_iter().all(|vertex| vertex.point().z < 0.1)
    })?;
    shell_open(&native, &open, 1.0)
}
