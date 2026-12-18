//! Revolve the upper half of the tube's disc about z. Its diameter sweeps the flat ring,
//! whose outward normal points down, so pushing that face out 2 moves it to z = -2.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_arc, make_line, offset_faces, revolve_profile_brep, BrepSolid};
use std::f64::consts::{PI, TAU};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (x, z) = (p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let section = [
        make_arc(p(10.0, 0.0, 0.0), x, z, 4.0, 0.0, PI)?,
        make_line(p(6.0, 0.0, 0.0), p(14.0, 0.0, 0.0))?,
    ];
    let half = revolve_profile_brep(&section, p(0.0, 0.0, 0.0), z, TAU)?;
    Ok(offset_faces(&half, &[p(0.0, -10.0, 0.0)], 2.0)?)
}
