//! A radius-6, height-8 cone shelled to wall 1, open at its base z = 0.
use crate::shared::{Refusal, Solid, find_face_id, revolve_xz_polygon, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = revolve_xz_polygon(&[[0.0, 0.0], [0.0, 8.0], [6.0, 0.0]], 16)?;
    let base = find_face_id(&native, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z.abs() < 1.0e-6)
    })?;
    shell_open(&native, &[base], 1.0)
}
