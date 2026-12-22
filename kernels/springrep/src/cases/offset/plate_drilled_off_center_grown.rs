//! A plate drilled off its center, grown.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::offset::grown;
use crate::shared::{at, e};
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 20.0);
    let thickness = param("thickness", 4.0);
    let radius = param("radius", 3.0);
    let x = param("x", 0.0);
    let y = param("y", 0.0);
    let growth = param("growth", 1.0);
    let plate = between(
        [-length / 2., -width / 2., 0.],
        [length / 2., width / 2., thickness],
        "plate",
    )?;

    let bore = cylinder(&at([x, y, -1.]), radius, thickness + 2., "hole").map_err(e)?;
    grown(&difference(&plate, &bore).map_err(e)?, growth)
}
