//! A rotor from z = 0 to 12 whose section at height z is the polygon through (−4, −3), (4, −3),
//! (4, 3), (1, 3), (1, 2), (−1, 2), (−1, 3) and (−4, 3), a keyway open in its top side, less the
//! disk of radius 1 about the origin, turned about z by 22.5° a unit of height: three quarters of a
//! turn in all; flat ends.
use crate::sketch::polygon;
use cad_kernel::build::{disc, screwed};
use cad_kernel::topo::Brep;

const HEIGHT: f64 = 12.;
const UP: [f64; 3] = [0., 0., 1.];

pub fn build() -> Result<Brep, String> {
    let mut section = polygon(&[[-4., -3., 0.], [4., -3., 0.], [4., 3., 0.], [1., 3., 0.],
                                [1., 2., 0.], [-1., 2., 0.], [-1., 3., 0.], [-4., 3., 0.]]);
    section.loops.extend(disc([0.; 3], UP, 1.).loops);
    // the whole section, its hole with it, carried up by a screw about z
    Ok(screwed(&section, [0.; 3], UP, (22.5 * HEIGHT).to_radians(), HEIGHT)?)
}
