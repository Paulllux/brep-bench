//! Round the top front edge past the front wall of a square through hole.
use springrep::blend::fillet;
use springrep::boolean::difference;
use springrep::topo::Brep;

use crate::shared::{boolean::between, e};

pub fn build() -> Result<Brep, String> {
    let block = between([0., 0., 0.], [40., 30., 20.], "block")?;
    let punch = between([16., 2., -1.], [24., 10., 21.], "hole")?;
    // The fillet refuses the narrow strip before the hole. Its cylinder
    // runs straight across the mouth, so the punch can trim the round last.
    let rounded = fillet(&block, &[("block.v_min", "block.end")], 6., "round").map_err(e)?;
    difference(&rounded, &punch).map_err(e)
}
