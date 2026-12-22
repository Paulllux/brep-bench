//! A shaft about z, of radius 10 from z = −10 to 4 and of radius 6 from there to 10, a groove cut
//! round its larger part by the torus of radii 10 and 2 about the origin; its shoulder at z = 4
//! then moved down by 4, halfway through the groove, to run from radius 6 to 8.
use crate::sketch::{faces_through, polygon};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{revolve, torus};
use cad_kernel::offset::normal_sweep;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

const UP: [f64; 3] = [0., 0., 1.];

pub fn build() -> Result<Brep, String> {
    let half = polygon(&[[0., 0., -10.], [10., 0., -10.], [10., 0., 4.], [6., 0., 4.],
                         [6., 0., 10.], [0., 0., 10.]]);
    let shaft = revolve(&half, [0.; 3], UP, TAU)?;
    let grooved = combined(&shaft, &torus([0.; 3], UP, 10., 2.)?, Op::Cut, 0.)?;
    // cad-kernel moves no face of a solid. The walls beside the shoulder are square to it, so the
    // moved shaft is the shaft less what the shoulder sweeps through as it moves: its sweep along
    // its normal, +z, taken the other way, from 4 into the shaft back to where it was.
    let shoulder = faces_through(&grooved, &[[8., 0., 4.]])?[0];
    Ok(combined(&grooved, &normal_sweep(&grooved, shoulder, [-4., 0.])?, Op::Cut, 0.)?)
}
