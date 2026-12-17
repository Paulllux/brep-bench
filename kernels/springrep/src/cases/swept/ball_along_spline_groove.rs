//! The box (−6, −6, −8)–(36, 26, 0) less everything a ball of radius 3 passes through as its
//! center runs along the cubic Bézier curve with control points (0, 0, 0), (10, 0, 0), (20, 20, 0)
//! and (30, 20, 0).
use springrep::boolean::difference;
use springrep::primitive::sphere;
use springrep::sweep::solid;
use springrep::topo::Brep;

use crate::shared::swept::{boxed, carried};
use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let block = boxed([-6.0, -6.0, -8.0], [36.0, 26.0, 0.0], "block")?;
    let ball = sphere(&at([0.0; 3]), 3.0, "ball").map_err(e)?;
    let cut = solid(&ball, &carried()?, "groove").map_err(e)?;
    difference(&block, &cut).map_err(e)
}
