//! Join the arm to the bored hub, then pass the same drill through the arm and bore.
use springrep::boolean::{difference, union};
use springrep::primitive::cylinder;
use springrep::topo::Brep;

use crate::shared::{at, boolean::between, e};

pub fn build() -> Result<Brep, String> {
    let hub = cylinder(&at([0., 0., 0.]), 12., 20., "hub").map_err(e)?;
    let drill = cylinder(&at([0., 0., -1.]), 8., 22., "bore").map_err(e)?;
    let tube = difference(&hub, &drill).map_err(e)?;
    let arm = between([0., -5., 5.], [40., 5., 15.], "arm")?;
    let lever = union(&tube, &arm).map_err(e)?;
    difference(&lever, &drill).map_err(e)
}
