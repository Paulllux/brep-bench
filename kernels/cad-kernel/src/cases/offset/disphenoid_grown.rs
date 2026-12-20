//! The tetrahedron on (a, b, c), (a, −b, −c), (−a, b, −c), (−a, −b, c), with a, b and c the
//! `half_length`, `half_width` and `half_height`, grown by `growth`. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`offset/tetrahedron-grown`).
use crate::params::param;
use cad_kernel::build::hull;
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (a, b, c) = (param("half_length", 3.), param("half_width", 3.), param("half_height", 3.));
    let corners = [[a, b, c], [a, -b, -c], [-a, b, -c], [-a, -b, c]];
    // the tetrahedron: its corners' convex hull
    Ok(grown(&hull(&corners)?, param("growth", 1.), Join::Round)?)
}
