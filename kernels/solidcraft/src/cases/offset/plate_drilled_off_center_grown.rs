//! A plate `length` × `width` × `thickness` from (−length/2, −width/2, 0) with a hole of radius
//! `radius` drilled through it along z, its axis through (`x`, `y`, 0), grown by `growth`: every
//! point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where
//! not given (`offset/drilled-plate-grown`).
//!
//! The drill cut from the plate; then SolidCraft's offset of the whole solid (`offset_solid`), its
//! convex edges rounded.
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, thickness) = (param("length", 20.0), param("width", 20.0), param("thickness", 4.0));
    let (radius, x, y) = (param("radius", 3.0), param("x", 0.0), param("y", 0.0));
    let growth = param("growth", 1.0);
    let plate = block((-length / 2.0, -width / 2.0, 0.0), (length / 2.0, width / 2.0, thickness))?;
    // the drill runs 1 past both faces
    let drill = zcyl(x, y, radius, -1.0, thickness + 1.0)?;
    solidcraft_kernel::offset_solid(&cut(&plate, &drill)?, growth, true)
}
