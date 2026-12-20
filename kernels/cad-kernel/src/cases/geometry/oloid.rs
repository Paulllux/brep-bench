//! The oloid: the convex hull of two circles of radius 10 in perpendicular planes, each through
//! the other's centre — one in the xy plane about the origin, the other in the xz plane about
//! (10, 0, 0). The kernel's hull of two circles, the developable ruled between them.
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (a, b) = (([0., 0., 0.], [0., 0., 1.], 10.), ([10., 0., 0.], [0., 1., 0.], 10.));
    Ok(cad_kernel::build::hull_of_circles(a, b)?)
}
