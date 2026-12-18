//! A sector of a ring about the z axis (radii 8 to 12, z from −1 to 1, polar angles 0° to 60°)
//! with a helical groove milled by a drum, the cylinder of radius 1 about the upright line through
//! (10, 0) from z = −0.5 to z = 0.5, carried along the screw about the z axis that rises 0.5 a
//! turn, from a turn of −140° to one of +140°.
//!
//! Built with the kernel's sweep of a solid: solidcore-ops' `screw_cut`, the block (the kernel's
//! revolve of its section) less everything the drum passes through along the screw.
use crate::bench::polygon;
use crate::shared::solid_sweep::{at_turn, z_screw};
use crate::Refusal;
use solidcore_ops::sweep::revolve;
use solidcore_ops::swept_volume::screw_cut;
use solidcore_ops::{make_cylinder, Body};

pub fn build() -> Result<Body, Refusal> {
    let (lead, start, stop) = (0.5, -140.0, 140.0);
    let section = polygon(&[[8.0, 0.0, -1.0], [12.0, 0.0, -1.0], [12.0, 0.0, 1.0], [8.0, 0.0, 1.0]]);
    let block = revolve(&section, [0.0; 3], [0.0, 0.0, 1.0], 60f64.to_radians(), true)?;
    let drum = at_turn(make_cylinder([10.0, 0.0, -0.5], 1.0, 1.0)?, start, lead)?;
    Ok(screw_cut(&block, &drum, &z_screw(start, stop, lead))?)
}
