//! The cylinder of radius 10 on the z axis from z = 0 to 10, its seam on the line x = 10, y = 0,
//! and the cone on the line x = −10, y = 0, a line of its wall, its base of radius 5 centred on
//! the bottom rim and its apex on the top rim, its seam toward +x through (−5, 0, 0): the cylinder less the cone.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::solids::singular::turned;
use crate::Refusal;
use brep_kernel::{make_cone_brep, make_cylinder_brep, BrepSolid};
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<BrepSolid, Refusal> {
    let up = p(0.0, 0.0, 1.0);
    let none = p(0.0, 0.0, 0.0);
    // the kernel's seam on an upright cylinder or cone runs along +y; a quarter turn clockwise
    // about each one's own axis puts it toward +x
    let cylinder = make_cylinder_brep(p(0.0, 0.0, 0.0), up, 10.0, 10.0)?;
    let cylinder = turned(&cylinder, p(0.0, 0.0, 0.0), up, -FRAC_PI_2, none)?;
    let cone = make_cone_brep(p(-10.0, 0.0, 0.0), up, 5.0, 0.0, 10.0)?;
    let cone = turned(&cone, p(-10.0, 0.0, 0.0), up, -FRAC_PI_2, none)?;
    Ok(cut(&cylinder, &cone)?)
}
