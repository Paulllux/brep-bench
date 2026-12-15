//! Every ball of radius 1 that fits in the L-prism contributes to the round.
//! Shrinking gives the locus of their centres. Growing it back swings the ball
//! round the concave edge at each end, leaving the middle of the edge sharp.
//! Rounding just the convex edges with rounds::rounded would mitre the two
//! cylinders there, where the case calls for a horn torus.
use crate::sketch::polygon;
use cad_kernel::build::prism;
use cad_kernel::offset::{grown, shrunk, Join};
use cad_kernel::topo::Brep;

const ROUND: f64 = 1.;

pub fn build() -> Result<Brep, String> {
    let floor = polygon(&[
        [0., 0., 0.], [9., 0., 0.], [9., 3., 0.],
        [3., 3., 0.], [3., 7., 0.], [0., 7., 0.],
    ]);
    let part = prism(&floor, 0., 5.)?;
    let centres = shrunk(&part, ROUND, Join::Round)?;
    Ok(grown(&centres, ROUND, Join::Round)?)
}
