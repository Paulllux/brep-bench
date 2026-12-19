//! The Reuleaux tetrahedron (four balls of radius 10 about A, B, C and D in common) grown by 1,
//! every point within 1 of it: SolidCraft's offset of the whole solid (`offset_solid`), its
//! convex edges rounded.
use crate::cases::boolean::meissner_body_round_a_corner::vertices;
use crate::solids::*;

pub fn build() -> R<Body> {
    let p = vertices();
    let mut solid = solidcraft_kernel::sphere(p[0], 10.0)?;
    for &c in &p[1..] {
        solid = common(&solid, &solidcraft_kernel::sphere(c, 10.0)?)?;
    }
    solidcraft_kernel::offset_solid(&solid, 1.0, true)
}
