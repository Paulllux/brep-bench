//! A cylinder of radius 5 on the z axis from z = 0 to z = 10, its top rim rounded 1 in across the
//! top and 3 down the side by a quarter ellipse.
//!
//! The kernel's two-distance round (`fillet_two_distances`) is a conic tangent to each face at its
//! distance from the edge, of middle weight sin(half the angle between the faces). The top is
//! square to the side all round the rim, so that is √2/2 on the control points (4, 10), (5,
//! 10) and (5, 7) in ρ and z: exactly the quarter ellipse. The first distance runs along the
//! face that faces up most, the top.
use crate::solids::*;

pub fn build() -> R<Body> {
    let c = zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?;
    solidcraft_kernel::fillet_two_distances(&c, &[v3(0.0, 5.0, 10.0)], [1.0, 3.0], false)
}
