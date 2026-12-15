//! A loft from the square 40 by 40 at z = 0 to the rectangle 30 by 10 at z = 30, both centered on the z
//! axis, shelled inward to a wall 2 thick, open at both ends.
use crate::solids::shell::shell;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{loft_profile_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let rectangle = |x: f64, y: f64, z: f64| polygon(&[p(-x, -y, z), p(x, -y, z), p(x, y, z), p(-x, y, z)]);
    let hopper = loft_profile_brep(&[rectangle(20.0, 20.0, 0.0)?, rectangle(15.0, 5.0, 30.0)?])?;
    shell(&hopper, &[p(0.0, 0.0, 0.0), p(0.0, 0.0, 30.0)], 2.0)
}
