//! A diamond prism fused into a square through-bore, leaving four triangular openings.
use springrep::boolean::{difference, union};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::boolean::between;
use crate::shared::swept::polygon;
use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let stock = between([-2., -2., 0.], [2., 2., 1.], "stock")?;
    let bore = between([-1., -1., 0.], [1., 1., 1.], "bore")?;
    let bored = difference(&stock, &bore).map_err(e)?;
    let diamond = polygon(&[(1.5, 0.), (0., 1.5), (-1.5, 0.), (0., -1.5)], "side");
    let plug = extrude(&diamond, &at([0., 0., 0.]), 1., "plug").map_err(e)?;
    union(&bored, &plug).map_err(e)
}
