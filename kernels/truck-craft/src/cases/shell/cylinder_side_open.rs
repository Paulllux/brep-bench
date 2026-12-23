//! A radius-5, height-10 cylinder shelled to wall 1, open at its curved side.
use crate::shared::{Refusal, Solid, collect_face_ids, shell_open, zcyl};
use truck_craft::modeling::Surface;

pub fn build() -> Result<Solid, Refusal> {
    let native = zcyl(0.0, 0.0, 0.0, 5.0, 10.0)?;
    let open = collect_face_ids(&native, |face| !matches!(face.surface(), Surface::Plane(_)))?;
    shell_open(&native, &open, 1.0)
}
