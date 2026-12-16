//! A tray shelled from a block standing from z = 0 to 20, whose plan is the L with corners (0, 0),
//! (60, 0), (60, 20), (20, 20), (20, 40) and (0, 40), every corner rounded to radius 5; the rim of
//! its bottom face rounded to radius 4 all the way round. Shelled inward to a wall 2 thick, open at
//! its top: every other face moves 2 inward onto its offset, the floor's round to radius 2.
//!
//! The block and its cavity are both the points within a distance of one core: the outline moved 4
//! inward (`build::offset`: the outside corners to radius 1, the inside one to 9), swept up from
//! z = 4. Grown by 4 (`offset::grown`, round) each side moves back out onto the outline, the floor
//! down to z = 0, and the rim between them is a quarter cylinder along each straight side and a
//! quarter of a torus's section round each corner, exactly: the block. Grown by 2 instead, every
//! face lies 2 inside the block's, the floor's round of radius 2 about the same axes: the cavity,
//! which runs out past the top.
//!
//! cad-kernel's shell refuses this block (`offset::shelled`, and `offset::shrunk` alike): the round
//! at an outside corner is a spindle torus, its tube of radius 4 about a circle of radius 1, and the
//! sweep of such a face along its normal is refused as passing its axis. So the cavity is grown
//! from the core rather than shrunk from the block.
use crate::l_outline::outline;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{kept, offset, prism};
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

const HEIGHT: f64 = 20.;
const ROUND: f64 = 4.;
const WALL: f64 = 2.;

/// The core grown by `r`, kept below `top`.
fn around(core: &Brep, r: f64, top: f64) -> Result<Brep, String> {
    Ok(kept(&grown(core, r, Join::Round)?, [0., 0., top], [0., 0., -1.], 0.)?)
}

pub fn build() -> Result<Brep, String> {
    // the core runs up past the top, so neither the block nor the cavity is rounded there
    let core = prism(&offset(&outline()?, ROUND)?, ROUND, HEIGHT + ROUND)?;
    let block = around(&core, ROUND, HEIGHT)?;
    let cavity = around(&core, ROUND - WALL, HEIGHT + WALL)?;
    Ok(combined(&block, &cavity, Op::Cut, 0.)?)
}
