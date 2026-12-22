//! Two sleeves about z from z = 0 to 12, one of radii 8 and 11 in the other of radii 11 and 14,
//! each with a window of 60° through its wall from z = 3 to 9, the outer's turned by φ from the
//! inner's: united, their common wall gone, the windows just open into one another or just miss.
//! Its numbers from `BREP_BENCH_PARAMS`.
use crate::params::param;
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::revolve;
use cad_kernel::geom::{Rigid, V};
use cad_kernel::topo::Brep;
use std::f64::consts::{FRAC_PI_3, TAU};

const UP: V = [0., 0., 1.];

/// The ring between the radii `r` and the heights `z`, turned about z from the angle `from`
/// through `angle`.
fn ring(r: [f64; 2], z: [f64; 2], from: f64, angle: f64) -> Result<Brep, String> {
    let section = polygon(&[[r[0], 0., z[0]], [r[1], 0., z[0]], [r[1], 0., z[1]], [r[0], 0., z[1]]]);
    Ok(revolve(&section.moved(&Rigid::turn([0.; 3], UP, from)), [0.; 3], UP, angle)?)
}

/// The sleeve between the radii `r`, its window from the angle `from` cut by a sector that runs
/// past the wall on both sides.
fn sleeve(r: [f64; 2], from: f64) -> Result<Brep, String> {
    let window = ring([r[0] - 1., r[1] + 1.], [3., 9.], from, FRAC_PI_3)?;
    Ok(combined(&ring(r, [0., 12.], 0., TAU)?, &window, Op::Cut, 0.)?)
}

pub fn build() -> Result<Brep, String> {
    let phi = FRAC_PI_3 + (1. - 2. * param("open_port", 1.)) * param("shift", 0.001);
    Ok(combined(&sleeve([8., 11.], 0.)?, &sleeve([11., 14.], phi)?, Op::Union, 0.)?)
}
