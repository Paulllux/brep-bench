//! SolidCraft's Shell (`shell`) hollows a body inward to a wall of the thickness, opening the faces
//! picked by points on them.
use crate::solids::*;

/// A ruled loft between the two rectangles, their corners in the same order round z, so that each
/// corner is joined to the corner facing it; then shelled open at both ends.
pub fn build() -> R<Body> {
    let at = |z: f64| Plane { origin: v3(0.0, 0.0, z), x: Vec3::X, y: Vec3::Y };
    let foot = [v2(-20.0, -20.0), v2(20.0, -20.0), v2(20.0, 20.0), v2(-20.0, 20.0)];
    let top = [v2(-15.0, -5.0), v2(15.0, -5.0), v2(15.0, 5.0), v2(-15.0, 5.0)];
    let hopper = solidcraft_kernel::loft(&[(at(0.0), Loop2::polygon(&foot)), (at(30.0), Loop2::polygon(&top))])?;
    // the foot and the top, each picked at its middle
    solidcraft_kernel::shell(&hopper, &[v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 30.0)], 2.0)
}
