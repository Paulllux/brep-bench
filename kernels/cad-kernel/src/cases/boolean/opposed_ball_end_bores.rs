//! The block 40 × 30 × 30 centred on the origin, bored down from its top at (−3, 0) and up from its
//! bottom at (3, 0) by a ball-ended mill of radius 5, the balls' centres stopping at z = g/2 and
//! −g/2: the two round ends just open into one another, or a web is left between them. Its numbers
//! from `BREP_BENCH_PARAMS`.
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::canal;
use cad_kernel::topo::Brep;

const RADIUS: f64 = 5.;
const HALF: [f64; 3] = [20., 15., 15.];

pub fn build() -> Result<Brep, String> {
    let gap = 8. + (1. - 2. * param("connected", 1.)) * param("step", 0.01);
    let blank = block(HALF.map(|h| -h), HALF)?;
    // each bore is what its ball sweeps, drawn straight out from where it stops (a canal that does
    // not turn) until it is clear of the block
    [1., -1.].into_iter().try_fold(blank, |part, side| {
        let stop = [-3. * side, 0., side * gap / 2.];
        let bore = canal(stop, RADIUS, stop, [0., 0., side], 0., HALF[2], "bore")?;
        Ok(combined(&part, &bore, Op::Cut, 0.)?)
    })
}
