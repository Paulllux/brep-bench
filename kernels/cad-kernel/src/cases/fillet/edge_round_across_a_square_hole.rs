//! A block, the box from the origin to (40, 30, 20), with the square hole from (16, 2) to (24, 10)
//! right through it along z; the edge where its front, y = 0, meets its top, z = 20, rounded to
//! radius 6 along its whole length. The round is wider than the strip of top before the hole, so
//! it runs on across the hole's mouth.
//!
//! cad-kernel's roll refuses a face that ends short of where the ball touches it: rolled on the
//! holed block, the strip of top in front of the hole ends 2 from the front, short of the ball's
//! touch 6 back, and the ball would roll on across the hole's mouth. So the edge is rounded on the
//! whole block and the hole cut after: the same solid, since the round's piece and the hole's
//! cutter are each taken away and the order of two cuts makes no difference to what is left.
use crate::sketch::{block, named};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

const RADIUS: f64 = 6.;

pub fn build() -> Result<Brep, String> {
    // every face named apart: a roll reads faces of one name (the block's sides are all ``) as
    // pieces of one face
    let stock = named(block([0., 0., 0.], [40., 30., 20.])?);
    // the edge, picked by a point on it; the ball rolls between the front and the top, and the
    // edge is convex, so the piece between it and the round is taken away
    let round = roll(&stock, [8., 0., 20.], RADIUS, tolerance(stock.size()))?;
    let op = if round.concave { Op::Union } else { Op::Cut };
    let rounded = combined(&stock, &round.piece, op, 0.)?;
    // the hole's cutter runs past the floor and the top: it takes the mouth's front edge out of
    // the round, and the hole's walls end on the round there
    let hole = block([16., 2., -1.], [24., 10., 21.])?;
    Ok(combined(&rounded, &hole, Op::Cut, 0.)?)
}
