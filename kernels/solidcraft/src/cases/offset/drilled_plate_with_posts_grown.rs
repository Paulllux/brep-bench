//! A plate `length` × `width` × `thickness` from (−length/2, −width/2, 0), with a row of `bores` +
//! `posts` round features of radius `radius` along y = 0, `pitch` apart and centered on the
//! plate's center: the first `bores` holes drilled through along z, the others posts standing
//! `rise` high on the plate's top; the whole grown by `growth`: every point within `growth` of it.
//! Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`offset/drilled-plate-grown`).
//!
//! Each hole cut from the plate and each post united with it; then SolidCraft's offset of the
//! whole solid (`offset_solid`), its convex edges rounded.
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, thickness) = (param("length", 20.0), param("width", 20.0), param("thickness", 4.0));
    let (bores, posts) = (param("bores", 1.0).round() as usize, param("posts", 0.0).round() as usize);
    let (radius, pitch, rise) = (param("radius", 3.0), param("pitch", 12.0), param("rise", 2.0));
    let growth = param("growth", 1.0);
    let n = bores + posts;
    let mut part = block((-length / 2.0, -width / 2.0, 0.0), (length / 2.0, width / 2.0, thickness))?;
    for k in 0..n {
        // the k-th feature's axis along x: the row centered on the plate's center
        let x = (k as f64 - (n as f64 - 1.0) / 2.0) * pitch;
        part = if k < bores {
            // a hole: the drill runs 1 past both faces
            cut(&part, &zcyl(x, 0.0, radius, -1.0, thickness + 1.0)?)?
        } else {
            // a post standing on the plate's top, one with it
            union(&part, &zcyl(x, 0.0, radius, thickness, thickness + rise)?)?
        };
    }
    solidcraft_kernel::offset_solid(&part, growth, true)
}
