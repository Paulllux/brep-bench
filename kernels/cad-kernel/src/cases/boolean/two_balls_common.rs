//! Balls of radius `radius` about the origin and `other` about (`x`, `y`, `z`): the solid common
//! to both. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/unequal-lens-aslant`).

use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::sphere;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (radius, other) = (param("radius", 5.511), param("other", 3.317));
    let center = [param("x", 4.231), param("y", 3.467), param("z", 2.653)];
    // each ball's poles on the vertical through its centre
    let first = sphere([0., 0., 0.], [0., 0., 1.], radius)?;
    let second = sphere(center, [0., 0., 1.], other)?;
    Ok(combined(&first, &second, Op::Common, 0.)?)
}
