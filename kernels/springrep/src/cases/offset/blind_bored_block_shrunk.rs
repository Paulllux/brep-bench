//! A block with a blind bore, shrunk.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::offset::shrunk;
use crate::shared::stock::every_edge;
use crate::shared::{at, e};
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 20.0);
    let height = param("height", 10.0);
    let fillet = param("fillet", 0.0);
    let shrink = param("shrink", 1.0);
    let diameter = param("diameter", 6.0);
    let depth = param("depth", 7.0);

    let b = between(
        [-length / 2., -width / 2., 0.],
        [length / 2., width / 2., height],
        "box",
    )?;
    let stock = if fillet > 0. {
        every_edge(&b, fillet)?
    } else {
        b
    };
    let bore = cylinder(
        &at([0., 0., height - depth]),
        diameter / 2.,
        depth + height,
        "bore",
    )
    .map_err(e)?;
    shrunk(&difference(&stock, &bore).map_err(e)?, shrink)
}
