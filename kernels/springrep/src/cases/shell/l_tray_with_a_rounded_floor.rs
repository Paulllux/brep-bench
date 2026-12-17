//! Round the entire lower rim of the L before shelling it from the top.
use springrep::blend::fillet;
use springrep::edit::Wall;
use springrep::topo::Brep;

use crate::shared::{e, parts::rounded_l, shell::shelled};

pub fn build() -> Result<Brep, String> {
    let plate = rounded_l(20.)?;
    let rounded = fillet(&plate, &[("plate.start", "plate.front")], 4., "floor").map_err(e)?;
    shelled(&rounded, &["plate.end"], 2., Wall::Inward, "tray")
}
