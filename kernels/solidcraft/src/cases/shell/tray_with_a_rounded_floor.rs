//! SolidCraft's Shell (`shell`) hollows a body inward to a wall of the thickness, opening the faces
//! picked by points on them. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not
//! given (`shell/rounded-tray` with its floor's edges rounded too).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (l, w, h) = (param("length", 20.0), param("width", 14.0), param("height", 10.0));
    let b = block((0.0, 0.0, 0.0), (l, w, h))?;
    // the four upright edges and the four edges of the floor, each picked by its middle
    let edges = [
        v3(0.0, 0.0, h / 2.0),
        v3(l, 0.0, h / 2.0),
        v3(l, w, h / 2.0),
        v3(0.0, w, h / 2.0),
        v3(l / 2.0, 0.0, 0.0),
        v3(l, w / 2.0, 0.0),
        v3(l / 2.0, w, 0.0),
        v3(0.0, w / 2.0, 0.0),
    ];
    let tray = solidcraft_kernel::fillet(&b, &edges, param("round", 2.0))?;
    solidcraft_kernel::shell(&tray, &[v3(l / 2.0, w / 2.0, h)], param("thickness", 1.0))
}
