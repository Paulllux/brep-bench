//! A D-shaft's end chamfered.
use crate::shared::shell::edges_where;
use crate::shared::{at, e};
use springrep::blend::chamfer_edges;
use springrep::boolean::split;
use springrep::math::Vec3;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let shaft = cylinder(&at([0.; 3]), 10., 30., "shaft").map_err(e)?;
    let (flat, _) = split(&shaft, Vec3::Y * 7., -Vec3::Y).map_err(e)?;
    let rim = edges_where(&flat, |p| (p.z - 30.).abs() < 1e-8);
    chamfer_edges(&flat, &rim, 2., "chamfer").map_err(e)
}
