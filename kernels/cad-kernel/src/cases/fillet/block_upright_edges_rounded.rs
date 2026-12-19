//! A block `length` × `width` × `height` at the origin, the first `count` of its upright edges, at
//! (x, y) = (`length`, `width`), (0, `width`), (0, 0), (`length`, 0), rounded to radius `round`.
//! Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`fillet/box-one-edge`).
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 10.), param("width", 10.), param("height", 10.));
    let count = param("count", 1.).round() as usize;
    let round = param("round", 2.);
    let mut solid = block([0., 0., 0.], [length, width, height])?;
    // the upright edges in the order they are rounded, each where it stands in x and y
    let edges = [[length, width], [0., width], [0., 0.], [length, 0.]];
    for [x, y] in &edges[..count] {
        // the edge is picked by a point on it; the kernel finds the two faces either side, rolls
        // the ball between them, and builds the piece of material between the edge and the round
        let rolled = roll(&solid, [*x, *y, height / 2.], round, tolerance(solid.size()))?;
        // a convex edge's round takes its piece away; a concave one's would fill it in
        let op = if rolled.concave { Op::Union } else { Op::Cut };
        solid = combined(&solid, &rolled.piece, op, 0.)?;
    }
    Ok(solid)
}
