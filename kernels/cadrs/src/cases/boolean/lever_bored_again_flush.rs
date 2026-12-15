//! A tube about the z axis, 20 high, of outside radius 12 and bore 8, united with an arm, the box from
//! (0, -5, 5) to (40, 5, 15), that reaches into the bore; then bored again by the same radius 8.
use crate::bench::{block, cut, cylinder, p3, union, V3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let hub = cylinder(k, p3(0.0, 0.0, 0.0), V3::z(), 12.0, 20.0)?;
    let bore = cylinder(k, p3(0.0, 0.0, -1.0), V3::z(), 8.0, 22.0)?;
    let tube = cut(k, hub, bore)?;
    let arm = block(k, p3(0.0, -5.0, 5.0), p3(40.0, 5.0, 15.0))?;
    let lever = union(k, tube, arm)?;
    let again = cylinder(k, p3(0.0, 0.0, -1.0), V3::z(), 8.0, 22.0)?;
    cut(k, lever, again)
}
