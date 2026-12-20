//! A disc of radius `radius` on z from z = −`thickness` to 0, `count` holes of radius `hole` on a
//! circle of radius `circle`, cut in turn. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`boolean/indexed-pattern`).

use crate::params::param;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::Rigid;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let (radius, thickness) = (param("radius", 20.), param("thickness", 5.));
    let holes = param("count", 6.).round() as usize;
    let (circle, hole) = (param("circle", 12.), param("hole", 2.));
    let up = [0., 0., 1.];
    let mut plate = prism(&disc([0., 0., -thickness], up, radius), 0., thickness)?;
    // the first drill at (circle, 0), running 1 past both faces
    let first = prism(&disc([circle, 0., -thickness - 1.], up, hole), 0., thickness + 2.)?;
    for k in 0..holes {
        // each the first turned about z by k of the count's parts of a turn, each its own cut
        let turn = Rigid::turn([0., 0., 0.], up, TAU * k as f64 / holes as f64);
        plate = combined(&plate, &first.moved(&turn), Op::Cut, 0.)?;
    }
    Ok(plate)
}
