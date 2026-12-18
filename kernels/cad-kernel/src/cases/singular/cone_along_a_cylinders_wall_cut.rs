//! A cylinder of radius 10 on the z axis from z = 0 to 10, and a cone on the line x = −10, y = 0,
//! a line of its wall: its base of radius 5 centred on the bottom rim, its apex on the top rim.
//! The cone cut from the cylinder.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{cone, disc, prism};
use cad_kernel::topo::Brep;

const RADIUS: f64 = 10.;
const HEIGHT: f64 = 10.;
const CONE_RADIUS: f64 = 5.;

pub fn build() -> Result<Brep, String> {
    // each seam on the side toward +x, as the case asks: the kernel's own, for an upright axis
    let cylinder = prism(&disc([0., 0., 0.], [0., 0., 1.], RADIUS), 0., HEIGHT)?;
    let spike = cone([-RADIUS, 0., 0.], [0., 0., 1.], CONE_RADIUS, 0., HEIGHT)?;
    Ok(combined(&cylinder, &spike, Op::Cut, 0.)?)
}
