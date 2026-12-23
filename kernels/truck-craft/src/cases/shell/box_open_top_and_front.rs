//! The 10 x 8 x 6 box shelled to wall 1, open at z = 6 and y = 0.
use crate::shared::{Refusal, Solid, block, collect_face_ids, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = block([0.0, 0.0, 0.0], [10.0, 8.0, 6.0])?;
    let open = collect_face_ids(&native, |face| {
        let all = |predicate: &dyn Fn(f64) -> bool| {
            face.vertex_iter().all(|vertex| predicate(vertex.point().z))
        };
        let _ = all;
        let top = face.vertex_iter().all(|vertex| vertex.point().z > 5.9);
        let front = face.vertex_iter().all(|vertex| vertex.point().y < 0.1);
        top || front
    })?;
    shell_open(&native, &open, 1.0)
}
