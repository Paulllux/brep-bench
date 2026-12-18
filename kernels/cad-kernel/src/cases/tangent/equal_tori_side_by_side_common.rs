//! Two tori of major radius 10 and minor radius 2 in the plane z = 0, their axes upright, centred
//! on the origin and on (6, 0, 0): the solid common to both. Both touch the planes z = ±2, along circles that
//! cross at (3, ±√91, ±2), where the two surfaces are tangent.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::torus;
use cad_kernel::topo::Brep;

const MAJOR: f64 = 10.;
const MINOR: f64 = 2.;
const APART: f64 = 6.;

pub fn build() -> Result<Brep, String> {
    let first = torus([0., 0., 0.], [0., 0., 1.], MAJOR, MINOR)?;
    let second = torus([APART, 0., 0.], [0., 0., 1.], MAJOR, MINOR)?;
    Ok(combined(&first, &second, Op::Common, 0.)?)
}
