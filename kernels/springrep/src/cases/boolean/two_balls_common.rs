//! Two balls, their common part.
use crate::params::param;
use crate::shared::boolean::ball;
use crate::shared::e;
use springrep::boolean::intersection;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 5.511);
    let other = param("other", 3.317);
    let x = param("x", 4.231);
    let y = param("y", 3.467);
    let z = param("z", 2.653);
    intersection(&ball([0.; 3], radius, "a")?, &ball([x, y, z], other, "b")?).map_err(e)
}
