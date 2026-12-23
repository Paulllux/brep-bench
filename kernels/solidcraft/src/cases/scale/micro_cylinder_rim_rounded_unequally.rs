//! A pin of radius 0.05 from z = 0 to z = 0.1, its rim rounded 0.01 across the top and 0.03 down
//! the side by a quarter ellipse: `fillet/elliptic-section-cylinder-rim` at a hundredth of its
//! size, each length written as the case gives it.
//!
//! The kernel's two-distance round (`fillet_two_distances`) is a conic tangent to each face at its
//! distance from the edge, of middle weight sin(half the angle between the faces). The top is
//! square to the side all round the rim, so that is √2/2 on the control points (0.04, 0.1), (0.05,
//! 0.1) and (0.05, 0.07) in ρ and z: exactly the quarter ellipse. The first distance runs along the
//! face that faces up most, the top.
use crate::solids::*;

pub fn build() -> R<Body> {
    let c = zcyl(0.0, 0.0, 0.05, 0.0, 0.1)?;
    solidcraft_kernel::fillet_two_distances(&c, &[v3(0.0, 0.05, 0.1)], [0.01, 0.03], false)
}
