//! The box from the origin to (40, 30, 20), drilled through from top to bottom by a hole of
//! diameter 8 whose axis passes through (20, 15, 10) leaning 30° from z toward +x, shrunk by 3/2.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let lean = 30f64.to_radians();
    let along = [lean.sin(), 0., lean.cos()];
    let reach = 30.;
    let from = [20. - reach * along[0], 15., 10. - reach * along[2]];
    let drill = prism(&disc(from, along, 4.), 0., 2. * reach)?;
    let drilled = combined(&block([0., 0., 0.], [40., 30., 20.])?, &drill, Op::Cut, 0.)?;
    Ok(shrunk(&drilled, 1.5, Join::Round)?)
}
