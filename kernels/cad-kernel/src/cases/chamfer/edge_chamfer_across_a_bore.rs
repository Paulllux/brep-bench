//! A block, the box from the origin to (40, 30, 20), bored right through along z by a hole of
//! radius 4 about the vertical line through (20, 6); the edge where its front, y = 0, meets its
//! top, z = 20, chamfered by 5 on both faces along its whole length. The bore comes as near the
//! front as y = 2, so the chamfer, the plane z = y + 15, cuts across the bore's mouth.
use crate::sketch::{block, named};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

const LEG: f64 = 5.;

pub fn build() -> Result<Brep, String> {
    // the drill runs past the floor and the top
    let drill = prism(&disc([20., 6., -1.], [0., 0., 1.], 4.), 0., 22.)?;
    let part = combined(&block([0., 0., 0.], [40., 30., 20.])?, &drill, Op::Cut, 0.)?;
    // every face named apart: a roll reads faces of one name (the block's sides are all ``) as
    // pieces of one face
    let part = named(part);
    // the edge, picked by a point on it clear of the bore: the edge runs whole from x = 0 to 40,
    // since the bore never reaches the front, and its flat, between two planes, is the plane
    // z = y + 15, exactly. The piece the flat cuts off runs across the bore's mouth, where it
    // cuts nothing but the bore's own emptiness and the wall round it.
    let flat = flat_along(&part, [10., 0., 20.], [LEG, LEG], None, tolerance(part.size()))?;
    Ok(combined(&part, &flat, Op::Cut, 0.)?)
}
