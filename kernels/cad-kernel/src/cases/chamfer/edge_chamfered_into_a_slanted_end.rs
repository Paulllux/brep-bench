//! The box from the origin to (40, 20, 12), its end at x = 40 cut aslant by the plane
//! x = 40 − y tan 20° − z tan 15°; the edge along x where its front y = 0 meets its top z = 12
//! chamfered 3 on both faces, the chamfer running out on the slanted end.
use crate::cases::fillet::edge_rounded_into_a_slanted_end::slanted;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let part = slanted()?;
    let piece = flat_along(&part, [15., 0., 12.], [3., 3.], None, tolerance(part.size()))?;
    Ok(combined(&part, &piece, Op::Cut, 0.)?)
}
