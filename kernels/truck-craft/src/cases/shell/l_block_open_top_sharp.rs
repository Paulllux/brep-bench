//! An L-shaped plate shelled inward to wall 1, open at its top, corners kept sharp.
use crate::shared::{Refusal, Solid, extrude_polygon, find_face_id, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = extrude_polygon(
        &[
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 5.0],
            [5.0, 5.0],
            [5.0, 15.0],
            [0.0, 15.0],
        ],
        8.0,
    )?;
    let top = find_face_id(&native, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z > 7.9)
    })?;
    shell_open(&native, &[top], 1.0)
}
