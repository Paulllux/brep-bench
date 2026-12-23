//! An L-shaped block shelled inward to wall 1, open at its step face y = 5.
use crate::shared::{Refusal, Solid, extrude_polygon, find_face_id, shell_open};

pub fn build() -> Result<Solid, Refusal> {
    let native = extrude_polygon(
        &[
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 20.0],
            [15.0, 20.0],
            [15.0, 5.0],
            [0.0, 5.0],
        ],
        20.0,
    )?;
    let step = find_face_id(&native, |face| {
        face.vertex_iter()
            .all(|vertex| (vertex.point().y - 5.0).abs() < 1.0e-6)
    })?;
    shell_open(&native, &[step], 1.0)
}
