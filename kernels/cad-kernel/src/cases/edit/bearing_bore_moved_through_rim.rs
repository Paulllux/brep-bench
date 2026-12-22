//! The disk of radius 10 about z from z = 0 to 6 with a through bore of radius 4 about the vertical
//! line through (4, 0), the bore's wall then moved along +x until its axis is at x = d: up to the
//! rim, or out through it. Its numbers from `BREP_BENCH_PARAMS`.
use crate::params::param;
use crate::sketch::deleted_through;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

const UP: [f64; 3] = [0., 0., 1.];
const THICKNESS: f64 = 6.;
const BORE: f64 = 4.;

pub fn build() -> Result<Brep, String> {
    let d = 6. + (2. * param("breakout", 1.) - 1.) * param("step", 1.);
    // the bore about the vertical line through (x, 0), running past both faces
    let bore = |x: f64| prism(&disc([x, 0., -1.], UP, BORE), 0., THICKNESS + 2.);
    let disk = prism(&disc([0.; 3], UP, 10.), 0., THICKNESS)?;
    let bored = combined(&disk, &bore(4.)?, Op::Cut, 0.)?;
    // cad-kernel moves no face of a solid sideways. The wall moved is the wall taken out, the ends
    // running on over the hole it leaves (`defeature::deleted`), and cut again where it went.
    let whole = deleted_through(&bored, &[[4., BORE, 3.]])?;
    Ok(combined(&whole, &bore(d)?, Op::Cut, 0.)?)
}
