//! The 5 mm chamfer crosses the mouth of a bore 2 mm from the front.
use springrep::blend::chamfer;
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

use crate::shared::{at, boolean::between, e};

pub fn build() -> Result<Brep, String> {
    let block = between([0., 0., 0.], [40., 30., 20.], "block")?;
    let drill = cylinder(&at([20., 6., -1.]), 4., 22., "bore").map_err(e)?;
    // The chamfer refuses the narrow strip of top in front of the bore.
    // Its wedge and the drill remove the same material in either order.
    let beveled = chamfer(&block, &[("block.v_min", "block.end")], 5., "bevel").map_err(e)?;
    difference(&beveled, &drill).map_err(e)
}
