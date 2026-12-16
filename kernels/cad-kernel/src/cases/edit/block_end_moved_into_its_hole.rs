//! The box from the origin to (40, 30, 10), drilled right through along z by a hole of radius 5
//! about the vertical line through (30, 15), its end face x = 40 then moved 12 back into the block,
//! to x = 28, across the hole, which is left a notch open through the end.
use crate::sketch::{block, faces_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::normal_sweep;
use cad_kernel::topo::Brep;

const MOVE: f64 = 12.;

pub fn build() -> Result<Brep, String> {
    // the drill runs past the floor and the top
    let drill = prism(&disc([30., 15., -1.], [0., 0., 1.], 5.), 0., 12.)?;
    let drilled = combined(&block([0., 0., 0.], [40., 30., 10.])?, &drill, Op::Cut, 0.)?;
    // cad-kernel moves no face of a solid. Every face beside the end (the floor, the top, the
    // front and the back) is square to it, so the end moved back along its normal leaves the
    // solid less what it sweeps through on the way: the end's sweep from its place to 12 inside
    // it, taken away. The sweep runs across the hole, so the hole's wall beyond x = 28 goes with
    // it and the end is left as two rectangles either side of the notch.
    let end = faces_through(&drilled, &[[40., 5., 5.]])?[0];
    Ok(combined(&drilled, &normal_sweep(&drilled, end, [-MOVE, 0.])?, Op::Cut, 0.)?)
}
