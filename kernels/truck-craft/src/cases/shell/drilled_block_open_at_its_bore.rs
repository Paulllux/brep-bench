//! A drilled block shelled inward to wall 1, open at its cylindrical bore.
use crate::shared::{Refusal, Solid, block, collect_face_ids, cut, shell_open, zcyl};
use truck_craft::modeling::Surface;

pub fn build() -> Result<Solid, Refusal> {
    let blank = block([0.0, 0.0, 0.0], [20.0, 20.0, 10.0])?;
    let bore = zcyl(10.0, 10.0, -1.0, 3.0, 12.0)?;
    let drilled = cut(&blank, &bore)?;
    let open = collect_face_ids(&drilled, |face| !matches!(face.surface(), Surface::Plane(_)))?;
    shell_open(&drilled, &open, 1.0)
}
