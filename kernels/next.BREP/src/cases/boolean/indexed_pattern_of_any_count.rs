//! A disc of radius `radius` on the z axis, from z = −`thickness` to z = 0, with `count` holes of
//! radius `hole` through it on the circle of radius `circle`: the first at (`circle`, 0), each other
//! the first turned about the z axis by one more `count`-th of a turn. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`boolean/indexed-pattern`).
//!
//! The holes are cut one after another, each by its own cylinder from a `thickness` below the disc
//! to a `thickness` above it.
use crate::params::param;
use crate::solids::boolean::{cut, turned_about_z};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};
use std::f64::consts::TAU;

pub fn build() -> Result<BrepSolid, Refusal> {
    let (radius, thickness) = (param("radius", 20.0), param("thickness", 5.0));
    let count = param("count", 6.0).round() as usize;
    let (circle, hole) = (param("circle", 12.0), param("hole", 2.0));
    let mut disc = make_cylinder_brep(p(0.0, 0.0, -thickness), p(0.0, 0.0, 1.0), radius, thickness)?;
    let first =
        make_cylinder_brep(p(circle, 0.0, -2.0 * thickness), p(0.0, 0.0, 1.0), hole, 3.0 * thickness)?;
    for k in 0..count {
        let drill = turned_about_z(&first, TAU * k as f64 / count as f64)?;
        disc = cut(&disc, &drill)?;
    }
    Ok(disc)
}
