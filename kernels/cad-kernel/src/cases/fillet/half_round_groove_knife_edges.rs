//! Cut the full-width groove along y, then roll a ball between each wall and the
//! groove where they meet tangentially. Pick both knife edges halfway along the cut.
use crate::sketch::{block, rolled};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let stock = block([0.; 3], [10., 10., 30.])?;
    let groove = disc([5., 0., 30.], [0., 1., 0.], 5.);
    let cutter = prism(&groove, -1., 11.)?;
    let part = combined(&stock, &cutter, Op::Cut, 0.)?;
    rolled(&part, &[[0., 5., 30.], [10., 5., 30.]], 3.)
}
