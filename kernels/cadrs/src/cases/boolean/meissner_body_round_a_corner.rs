//! A Meissner body of width 10: the Reuleaux tetrahedron (four balls of radius 10 in common) on
//! A = (0, 0, 0), B = (10, 0, 0), C = (5, 5√3, 0), D = (5, 5√3/3, 10√(2/3)), its three edges at A
//! (AB, AC, AD) rounded.
//!
//! Each rounded edge XY (opposite vertices Z, W): its lemon is a sketch on a plane holding the
//! line XY (the chord XY and the arc of radius 10 through X and Y bulging away from the circle's
//! centre, 5√3 from XY's midpoint), revolved a whole turn about XY. Its wedge is a rhombus
//! sketched square to XY at its midpoint, its sides along the half-planes XYZ and XYW continued
//! past XY, extruded 40 both ways. The wedge less the lemon is cut from the tetrahedron.
use crate::shared::boolean::meissner;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    meissner(k, &[(0, 1), (0, 2), (0, 3)])
}
