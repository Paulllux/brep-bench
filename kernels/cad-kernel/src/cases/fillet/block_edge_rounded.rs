//! A block `length` × `width` × `height` at the origin, its edge where x = `length` meets
//! y = `width` rounded to radius `round`. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`fillet/box-one-edge`).
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 10.), param("width", 10.), param("height", 10.));
    let round = param("round", 2.);
    let solid = block([0., 0., 0.], [length, width, height])?;
    // the edge is picked by a point on it; the kernel finds the two faces either side, rolls the
    // ball between them, and builds the piece of material between the edge and the round
    let rolled = roll(&solid, [length, width, height / 2.], round, tolerance(solid.size()))?;
    // a convex edge's round takes its piece away; a concave one's would fill it in
    let op = if rolled.concave { Op::Union } else { Op::Cut };
    Ok(combined(&solid, &rolled.piece, op, 0.)?)
}
