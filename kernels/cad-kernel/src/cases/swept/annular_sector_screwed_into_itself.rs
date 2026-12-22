//! The solid a quarter of a hollow cylinder fills — radii 2 and 5 about z, from z = 0 to 5, in the
//! first quadrant — screwed about z through a turn and a half, rising 1 a radian, over its own path.
//!
//! cad-kernel's sweep of a solid (`sweeps::sweep`) refuses the sector: its round walls lie on the
//! very cylinders its upright edges sweep ("a blend and a cylinder coincide"). The sector is what a
//! box standing on its two flat sides has between the radii 2 and 5, and the screw keeps every
//! point at its distance from z: so what the sector fills is what the box fills between those
//! radii. The box is swept by the kernel, the whole motion at once, and what of it lies
//! in the ring is kept.
use crate::sketch::block;
use cad_kernel::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::{tolerance, V};
use cad_kernel::sweeps::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::{PI, TAU};

const UP: V = [0., 0., 1.];
const INNER: f64 = 2.;
const OUTER: f64 = 5.;
const HEIGHT: f64 = 5.;
const ROLL: f64 = 3. * PI;

pub fn build() -> Result<Brep, String> {
    // the box reaches past the outer radius
    let bar = block([0.; 3], [OUTER + 1., OUTER + 1., HEIGHT])?;
    // the screw about z: a radian a radian of the roll, rising 2π a turn
    let path = Trajectory::Twist(Screw { origin: [0.; 3], axis: UP, ratio: 1., advance: TAU });
    let swept = sweep(&bar, &path, [0., ROLL], tolerance(bar.size()))
        .map_err(|why| format!("the box's sweep not built: {why:?}"))?;
    // the ring, as tall as the sweep. A sweep cut from a blank is far cheaper than the sweep built
    // whole: what it leaves of the ring is cut from the ring in its turn
    let mut section = disc([0.; 3], UP, OUTER);
    section.loops.extend(disc([0.; 3], UP, INNER).loops);
    let ring = prism(&section, 0., HEIGHT + ROLL)?;
    let left = combined(&ring, &swept, Op::Cut, 0.)?;
    Ok(combined(&ring, &left, Op::Cut, 0.)?)
}
