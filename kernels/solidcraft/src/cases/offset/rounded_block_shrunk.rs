//! A block `length` × `width` × `height` from the origin, its twelve edges rounded to `round` in
//! one fillet, each picked by its middle, shrunk by `shrink`: every point at least `shrink` inside
//! it, SolidCraft's offset of the whole solid inward (`offset_solid`, rounded), the moved faces
//! that cross trimmed and merged. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where
//! not given.
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 10.0), param("width", 8.0), param("height", 6.0));
    let (round, shrink) = (param("round", 1.0), param("shrink", 2.0));
    let mut body = block((0.0, 0.0, 0.0), (length, width, height))?;
    if round > 0.0 {
        let (x, y, z) = (length / 2.0, width / 2.0, height / 2.0);
        let mut edges = Vec::new();
        for a in [0.0, 1.0] {
            for b in [0.0, 1.0] {
                // along x, along y and along z
                edges.extend([v3(x, a * width, b * height), v3(a * length, y, b * height), v3(a * length, b * width, z)]);
            }
        }
        body = solidcraft_kernel::fillet(&body, &edges, round)?;
    }
    solidcraft_kernel::offset_solid(&body, -shrink, true)
}
