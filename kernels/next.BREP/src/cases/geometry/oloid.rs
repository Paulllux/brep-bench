//! The hull of two radius-10 circles in perpendicular planes, each through the other's centre.
//! The ends of each ruling must share a supporting plane. A loft at equal parameters misses it.
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    Err("next.BREP has no developable hull operation for two circles with a common tangent plane along each ruling".into())
}
