//! A round run over the end of a larger round.
use crate::shared::e;
use crate::shared::shell::edges_where;
use crate::shared::stock::rounded_front;
use springrep::blend::fillet_edges;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let b = rounded_front()?;
    // On the right end only the bottom and back edges touch the bottom back corner.
    let rim = edges_where(&b, |p| (p.x - 30.).abs() < 1e-8 && (p.y < 19. || p.z > 1.));
    fillet_edges(&b, &rim, 1.5, "blend").map_err(e)
}
