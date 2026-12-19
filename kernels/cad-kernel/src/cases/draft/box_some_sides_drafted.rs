//! The box from the origin to (`length`, `width`, `height`), the first `count` of its four sides —
//! front (y = 0), right (x = `length`), back (y = `width`), left (x = 0) — drafted about the plane
//! z = `neutral` until they make `slope` degrees with the floor: a draft of 90 − `slope` degrees,
//! inward as they rise (outward past 90). Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`draft/box-four-sides`).
use crate::params::param;
use crate::sketch::{block, drafted_face};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 12.), param("height", 10.));
    let count = param("count", 4.).round() as usize;
    let (neutral, draft) = (param("neutral", 0.), (90. - param("slope", 85.)).to_radians());
    // the sides in their order, front, right, back and left: a point of each one's line in the
    // neutral plane, and the way it faces; the first `count` of them are drafted
    let sides = [([0., 0., neutral], [0., -1., 0.]), ([length, 0., neutral], [1., 0., 0.]),
                 ([length, width, neutral], [0., 1., 0.]), ([0., 0., neutral], [-1., 0., 0.])];
    let leaning = &sides[..count];
    // cad-kernel drafts a profile as it extrudes it, every side of it alike, not chosen faces of
    // a solid. A drafted side is its plane turned about its line in the neutral plane, so the
    // drafted box is a block kept inside each turned plane (`drafted_face`). A side that leans
    // out past the box takes material in, which keeping cannot add: so the block kept is the box
    // run on past each side to be drafted, by twice its height (a side leans 45° at most, and so
    // stands within the height of where it stood upright). The sides not drafted are the box's own
    let reach = 2. * height;
    let (mut lo, mut hi) = ([0., 0., 0.], [length, width, height]);
    for (_, outward) in leaning {
        for k in 0..2 {
            if outward[k] < 0. { lo[k] -= reach }
            if outward[k] > 0. { hi[k] += reach }
        }
    }
    let mut solid = block(lo, hi)?;
    for &(on, outward) in leaning {
        solid = drafted_face(&solid, on, outward, draft)?;
    }
    Ok(solid)
}
