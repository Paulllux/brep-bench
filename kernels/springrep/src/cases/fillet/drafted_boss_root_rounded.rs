//! A drafted boss's root rounded, through its conical corners.
use crate::shared::e;
use crate::shared::shell::edges_where;
use crate::shared::stock::boss;
use springrep::blend::fillet_edges;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let b = boss()?;
    let rim = edges_where(&b, |p| (p.z - 5.).abs() < 1e-8 && p.x.abs() < 20.);
    fillet_edges(&b, &rim, 2., "root").map_err(e)
}
