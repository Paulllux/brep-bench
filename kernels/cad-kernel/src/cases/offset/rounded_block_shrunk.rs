//! A block `length` × `width` × `height` at the origin, its twelve edges rounded to `round`, shrunk
//! by `shrink`: every point at least `shrink` inside it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given.
use crate::params::param;
use crate::sketch::block;
use cad_kernel::geom::tolerance;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 10.), param("width", 8.), param("height", 6.));
    let (round, shrink) = (param("round", 1.), param("shrink", 2.));
    let mut solid = block([0., 0., 0.], [length, width, height])?;
    if round > 0. {
        let edges: Vec<usize> = (0..solid.edges().len()).collect();
        solid = rounded(&solid, &edges, round, tolerance(solid.size()))?;
    }
    Ok(shrunk(&solid, shrink, Join::Round)?)
}
