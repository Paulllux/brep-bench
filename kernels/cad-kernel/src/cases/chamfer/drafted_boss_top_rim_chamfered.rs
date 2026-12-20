//! A plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on the rectangle from (−15, −10) to
//! (15, 10) with its corners rounded to 5, 12 tall, its sides drafted 5° in as they rise (each
//! corner a piece of a cone); the rim of its top, four straight edges and four arcs, one tangent
//! chain, chamfered 3/2 on both faces: a plane along each side and a piece of a cone at each
//! corner.
//!
//! Each of the rim's eight edges is chamfered by `fillet::flat_along` against the boss as it
//! stands, and the eight pieces are taken off in turn. `flat_along` reads a leg as how far the
//! flat's edge on a face stands from the other face, so 3/2 back along a face meeting the other at
//! 95° is a leg of (3/2) sin 95°, (3/2) cos 5°, on each.
use crate::cases::fillet::drafted_boss_root_rounded::{boss, rim, top_inset};
use crate::sketch::named;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let part = named(boss()?);
    let tol = tolerance(part.size());
    let leg = 1.5 * 5f64.to_radians().cos();
    let pieces = rim(17., top_inset()).iter()
        .map(|&at| flat_along(&part, at, [leg, leg], None, tol).map_err(|e| format!("the rim at {at:?}: {e}")))
        .collect::<Result<Vec<_>, String>>()?;
    pieces.iter().try_fold(part.clone(), |p, piece| combined(&p, piece, Op::Cut, 0.).map_err(String::from))
}
