//! A loft from the square 40 by 40 at z = 0 to the rectangle 30 by 10 at z = 30, both centered on the z
//! axis, shelled inward to a wall 2 thick, open at both ends.
use crate::bench::p3;
use crate::shared::loft::loft;
use crate::shared::shell::{shell_inward, Joins};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let foot = Profile::of(Plane::xy(0.0), vec![Loop::rectangle(-20.0, -20.0, 20.0, 20.0)]);
    let top = Profile::of(Plane::xy(30.0), vec![Loop::rectangle(-15.0, -5.0, 15.0, 5.0)]);
    let hopper = loft(k, vec![foot, top])?;
    shell_inward(k, hopper, &[p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 30.0)], 2.0, Joins::Sharp)
}
