//! A shaft of radius 10 on the z axis from z = 0 to z = 30, flattened where y > 7 (a D-flat 3
//! deep), its end at z = 30 chamfered by 2 on both faces round its whole rim: a cone on the arc and
//! a plane on the flat's straight edge, mitred where they meet.
//!
//! Each of the rim's two edges is chamfered by `fillet::flat_along` against the shaft as it
//! stands, and the two pieces are taken off in turn.
use crate::sketch::named;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, kept, prism};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let shaft = prism(&disc([0., 0., 0.], [0., 0., 1.], 10.), 0., 30.)?;
    let shaft = named(kept(&shaft, [0., 7., 0.], [0., -1., 0.], 0.)?);
    let tol = tolerance(shaft.size());
    let pieces = [[0., -10., 30.], [0., 7., 30.]].iter()
        .map(|&at| flat_along(&shaft, at, [2., 2.], None, tol).map_err(|e| format!("the rim at {at:?}: {e}")))
        .collect::<Result<Vec<_>, String>>()?;
    pieces.iter().try_fold(shaft.clone(), |part, piece| combined(&part, piece, Op::Cut, 0.).map_err(String::from))
}
