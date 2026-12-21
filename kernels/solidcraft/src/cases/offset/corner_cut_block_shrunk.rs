//! The box from the origin to (30, 20, 12), its corner at the origin cut off by the plane
//! x/12 + y/8 + z/4 = 1, shrunk by 3: every point at least 3 inside it, SolidCraft's offset of the
//! whole solid inward (`offset_solid`, rounded). The block is SolidCraft's convex polyhedron of its
//! seven half-spaces.
use crate::solids::*;
use solidcraft_kernel::{convex_polyhedron, HalfSpace};

/// The box from the origin to `top`, its corner at the origin cut off by x/12 + y/8 + z/4 = 1.
pub fn corner_cut_block(top: (f64, f64, f64)) -> R<Body> {
    let (x, y, z) = top;
    // each face's outward normal and its distance along it from the origin; the cut's plane is
    // (2, 3, 6)·p = 24, its unit normal (2, 3, 6)/7, facing the corner
    let faces = [
        HalfSpace { n: v3(-1.0, 0.0, 0.0), d: 0.0 },
        HalfSpace { n: v3(1.0, 0.0, 0.0), d: x },
        HalfSpace { n: v3(0.0, -1.0, 0.0), d: 0.0 },
        HalfSpace { n: v3(0.0, 1.0, 0.0), d: y },
        HalfSpace { n: v3(0.0, 0.0, -1.0), d: 0.0 },
        HalfSpace { n: v3(0.0, 0.0, 1.0), d: z },
        HalfSpace { n: v3(-2.0 / 7.0, -3.0 / 7.0, -6.0 / 7.0), d: -24.0 / 7.0 },
    ];
    convex_polyhedron(&faces)
}

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&corner_cut_block((30.0, 20.0, 12.0))?, -3.0, true)
}
