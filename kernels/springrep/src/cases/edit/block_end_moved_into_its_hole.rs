//! Move the end past the drill axis, opening the hole into a notch.
use springrep::boolean::difference;
use springrep::edit::offset_faces;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

use crate::shared::{at, boolean::between, e, edit::faces};

pub fn build() -> Result<Brep, String> {
    let block = between([0., 0., 0.], [40., 30., 10.], "block")?;
    let drill = cylinder(&at([30., 15., -1.]), 5., 12., "hole").map_err(e)?;
    let drilled = difference(&block, &drill).map_err(e)?;
    let end = faces(&drilled, &["block.u_max"])?;
    let by = end.into_iter().map(|f| (f, -12.)).collect();
    offset_faces(&drilled, &by).map_err(e)
}
