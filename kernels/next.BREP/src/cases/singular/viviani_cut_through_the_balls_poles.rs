//! The ball of radius 10 about the origin, its poles on the z axis and its seam through
//! (10, 0, 0), and the cylinder of radius 5 on the line x = 0, y = 5 from z = −12 to z = 12, its
//! seam on the line x = 0, y = 0: the ball less the cylinder, Viviani's curve running through both poles.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, make_sphere_brep_framed, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let ball = make_sphere_brep_framed(p(0.0, 0.0, 0.0), 10.0, p(0.0, 0.0, 1.0),
                                       Some(p(1.0, 0.0, 0.0)))?;
    // the kernel's seam on a cylinder along −z runs along −y: built downward from z = 12, it lies
    // on the line x = 0, y = 0
    let cylinder = make_cylinder_brep(p(0.0, 5.0, 12.0), p(0.0, 0.0, -1.0), 5.0, 24.0)?;
    Ok(cut(&ball, &cylinder)?)
}
