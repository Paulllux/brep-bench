//! SolidCraft's Shell (`shell`) hollows a body inward to a wall of the thickness, opening the faces
//! picked by points on them.
//! The ball of radius `radius` below the plane `height` above its lowest point, open at the cut;
//! its numbers from `BREP_BENCH_PARAMS`, the public instance's (`shell/sphere-open-at-a-cap`)
//! where not given.
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (radius, height, thickness) = (param("radius", 5.0), param("height", 8.0), param("thickness", 1.0));
    let (z, s) = (height - radius, 2.0 * radius);
    let ball = solidcraft_kernel::sphere(Vec3::ZERO, radius)?;
    // everything above the plane z = height − radius cut away
    let below = cut(&ball, &block((-s, -s, z), (s, s, s))?)?;
    solidcraft_kernel::shell(&below, &[v3(0.0, 0.0, z)], thickness)
}
