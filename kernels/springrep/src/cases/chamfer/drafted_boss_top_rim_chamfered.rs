//! A drafted boss's top rim chamfered, through its conical corners.
use crate::shared::e;
use crate::shared::shell::edges_where;
use crate::shared::stock::boss;
use springrep::blend::chamfer_edges;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let b = boss()?;
    let rim = edges_where(&b, |p| (p.z - 17.).abs() < 1e-8);
    chamfer_edges(&b, &rim, 1.5, "blend").map_err(e)
}
