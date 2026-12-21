//! The box from the origin to (40, 20, 12), its end cut aslant by the plane
//! x = 40 − y tan 20° − z tan 15°, then the edge along x where its front y = 0 meets its top
//! z = 12 chamfered by 3 on both faces, the chamfer ending on the slanted end.
use crate::solids::*;

pub fn build() -> R<Body> {
    let b = block((0.0, 0.0, 0.0), (40.0, 20.0, 12.0))?;
    // the half-space beyond the plane: a block on x > 0 turned so that +x goes to the plane's
    // normal n = (1, tan 20°, tan 15°), about x × n, then moved to the plane's point (40, 0, 0)
    let (ty, tz) = (20f64.to_radians().tan(), 15f64.to_radians().tan());
    let n = (1.0 + ty * ty + tz * tz).sqrt();
    let beyond = block((0.0, -100.0, -100.0), (100.0, 100.0, 100.0))?;
    let beyond = solidcraft_kernel::transform(&beyond, v3(40.0, 0.0, 0.0), Vec3::ZERO, v3(0.0, -tz, ty), (1.0 / n).acos())?;
    let slanted = cut(&b, &beyond)?;
    solidcraft_kernel::chamfer(&slanted, &[v3(10.0, 0.0, 12.0)], 3.0)
}
