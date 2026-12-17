//! The 5 mm chamfer crosses the mouth of a bore 2 mm from the front.
use springrep::blend::chamfer;
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

use crate::shared::{at, boolean::between, e};

pub fn build() -> Result<Brep, String> {
    let block = between([0., 0., 0.], [40., 30., 20.], "block")?;
    let drill = cylinder(&at([20., 6., -1.]), 4., 22., "bore").map_err(e)?;
    let bored = difference(&block, &drill).map_err(e)?;
    chamfer(&bored, &[("block.v_min", "block.end")], 5., "bevel").map_err(e)
}
