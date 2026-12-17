//! A 2 mm chamfer follows the entire top rim, including the reentrant corner.
use springrep::blend::chamfer;
use springrep::topo::Brep;

use crate::shared::{e, parts::rounded_l};

pub fn build() -> Result<Brep, String> {
    let plate = rounded_l(12.)?;
    chamfer(&plate, &[("plate.end", "plate.front")], 2., "bevel").map_err(e)
}
