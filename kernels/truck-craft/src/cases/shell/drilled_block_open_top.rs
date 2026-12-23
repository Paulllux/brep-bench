//! A drilled block shelled inward to wall 1, open at its top face.
use crate::shared::{Refusal, Solid, block, cut, find_face_id, shell_open, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let blank = block([0.0, 0.0, 0.0], [20.0, 20.0, 10.0])?;
    let bore = zcyl(10.0, 10.0, -1.0, 3.0, 12.0)?;
    let drilled = cut(&blank, &bore)?;
    let top = find_face_id(&drilled, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z > 9.9)
    })?;
    shell_open(&drilled, &[top], 1.0)
}
