//! The solid common to two cylinders of radius `radius` and length `length`, whose axes cross at
//! the origin, the middle of each, at `angle` degrees: one along x, the other `angle` from it in
//! the xy plane. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/steinmetz-common`).

use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (radius, angle, length) = (param("radius", 5.), param("angle", 90.).to_radians(), param("length", 30.));
    let turned = [angle.cos(), angle.sin(), 0.];
    // each a disc at one end, square to its axis, swept along it
    let along_x = prism(&disc([-length / 2., 0., 0.], [1., 0., 0.], radius), 0., length)?;
    let end = [-length / 2. * turned[0], -length / 2. * turned[1], 0.];
    let aslant = prism(&disc(end, turned, radius), 0., length)?;
    Ok(combined(&along_x, &aslant, Op::Common, 0.)?)
}
