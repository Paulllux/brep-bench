//! A drafted pocket's floor rounded, through its conical corners.
use crate::shared::boolean::between;
use crate::shared::e;
use crate::shared::shell::edges_where;
use crate::shared::stock::drafted;
use springrep::blend::fillet_edges;
use springrep::boolean::difference;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let b = between([-30., -25., 0.], [30., 25., 20.], "block")?;
    let tool = drafted([15., 10.], 8., 14., -5., true)?;
    let pocket = difference(&b, &tool).map_err(e)?;
    let rim = edges_where(&pocket, |p| (p.z - 8.).abs() < 1e-8);
    fillet_edges(&pocket, &rim, 2., "round").map_err(e)
}
