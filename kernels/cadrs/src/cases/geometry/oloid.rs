//! The oloid: the convex hull of two circles of radius 10, one in the xy plane about the origin,
//! one in the xz plane about (10, 0, 0).
//!
//! cadrs has no convex hull, and no developable surface spanned between two curves: its curve
//! loft (`loft_curves`) joins sections by their parameters, not along the lines where a plane
//! touches both circles, so it would make a different surface. Refused.
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(_k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    Err(Refusal::from(
        "cadrs has no convex hull of curves or solids, and no developable (tangent-plane-ruled) \
         surface between two curves; its curve loft rules by parameter, not the oloid's surface",
    ))
}
