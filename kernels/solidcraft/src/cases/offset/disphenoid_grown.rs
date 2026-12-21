//! The disphenoid with corners (a, b, c), (a, −b, −c), (−a, b, −c) and (−a, −b, c), a, b and c its
//! `half_length`, `half_width` and `half_height`, grown by `growth`: every point within `growth`
//! of it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`offset/tetrahedron-grown`).
//!
//! The tetrahedron is SolidCraft's convex polyhedron of the four half-spaces its faces bound; then
//! SolidCraft's offset of the whole solid (`offset_solid`), its convex edges rounded.
use crate::params::param;
use crate::solids::*;
use solidcraft_kernel::{convex_polyhedron, HalfSpace};

pub fn build() -> R<Body> {
    let (a, b, c) = (param("half_length", 3.0), param("half_width", 3.0), param("half_height", 3.0));
    let growth = param("growth", 1.0);
    // the face opposite corner (sx·a, sy·b, sz·c) has the outward normal −(sx/a, sy/b, sz/c) made
    // unit, and passes through the other three corners, each giving n·p = 1 before the scaling
    let corners = [[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]];
    let faces: Vec<HalfSpace> = corners
        .iter()
        .map(|s| {
            let (nx, ny, nz) = (-s[0] / a, -s[1] / b, -s[2] / c);
            let len = (nx * nx + ny * ny + nz * nz).sqrt();
            HalfSpace { n: v3(nx / len, ny / len, nz / len), d: 1.0 / len }
        })
        .collect();
    let tetrahedron = convex_polyhedron(&faces)?;
    solidcraft_kernel::offset_solid(&tetrahedron, growth, true)
}
