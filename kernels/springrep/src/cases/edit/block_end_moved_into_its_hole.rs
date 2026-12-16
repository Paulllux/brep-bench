//! Move the end past the drill axis, opening the hole into a notch.
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

use crate::shared::thicken::{sheet_of, thickened_sheet};
use crate::shared::{at, boolean::between, e};

pub fn build() -> Result<Brep, String> {
    let block = between([0., 0., 0.], [40., 30., 10.], "block")?;
    let drill = cylinder(&at([30., 15., -1.]), 5., 12., "hole").map_err(e)?;
    let drilled = difference(&block, &drill).map_err(e)?;
    // Moving the face directly cannot split it at the bore. Its neighbors
    // are square to it, so remove the slab the end sweeps on its way back.
    let end = sheet_of(&drilled, &["block.u_max"])?;
    difference(&drilled, &thickened_sheet(&end, 0., 12.)?).map_err(e)
}
