//! A cylinder of radius `radius` on z from z = 0 to `height`, the rim of its top face rounded to
//! radius `round`. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`fillet/cylinder-rim`).
use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (radius, height, round) = (param("radius", 5.), param("height", 10.), param("round", 1.));
    let cylinder = prism(&disc([0., 0., 0.], [0., 0., 1.], radius), 0., height)?;
    // the rim is picked by a point on it; the kernel rolls the ball round the loop where the top
    // meets the side and builds the ring of material outside the round
    let rolled = roll(&cylinder, [0., radius, height], round, tolerance(cylinder.size()))?;
    let op = if rolled.concave { Op::Union } else { Op::Cut };
    Ok(combined(&cylinder, &rolled.piece, op, 0.)?)
}
