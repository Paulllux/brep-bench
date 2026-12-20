//! The plate from (−20, −20, 0) to (20, 20, 10) with a hole on the z axis: a bore of diameter 8
//! from the bottom up to z = 6, then a 90° countersink widening to diameter 16 at the top; shrunk by 1.
use crate::sketch::{block, polygon};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::revolve;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    // the hole's half section in the plane y = 0, run past the plate's faces, turned about z
    let section = polygon(&[[0., 0., -1.], [4., 0., -1.], [4., 0., 6.], [9., 0., 11.], [0., 0., 11.]]);
    let hole = revolve(&section, [0., 0., 0.], [0., 0., 1.], TAU)?;
    let plate = combined(&block([-20., -20., 0.], [20., 20., 10.])?, &hole, Op::Cut, 0.)?;
    Ok(shrunk(&plate, 1., Join::Round)?)
}
