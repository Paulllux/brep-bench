//! The disphenoid with corners (a, b, c), (a, −b, −c), (−a, b, −c) and (−a, −b, c), a, b and c the
//! `half_length`, `half_width` and `half_height`, grown by `growth` to its parallel body: its faces
//! moved out, its edges pieces of cylinders and its corners pieces of balls of radius `growth`.
//! Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`offset/tetrahedron-grown`).
//!
//! The disphenoid is the regular tetrahedron with corners (1, 1, 1), (1, −1, −1), (−1, 1, −1) and
//! (−1, −1, 1) stretched by a, b and c along x, y and z. That tetrahedron is the kernel's
//! three-sided pyramid with edges 2√2 and height 4/√3, its base centred on the origin, turned so
//! that its axis runs along (1, 1, 1) and moved so that its base is the face opposite (1, 1, 1),
//! centred on (−1/3, −1/3, −1/3); the stretch is applied in the same map.
use crate::params::param;
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_pyramid_brep, transform_brep, AffineTransform, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (a, b, c) = (param("half_length", 3.0), param("half_width", 3.0), param("half_height", 3.0));
    let growth = param("growth", 1.0);
    let (edge, height) = (2.0 * 2f64.sqrt(), 4.0 / 3f64.sqrt());
    let pyramid = make_pyramid_brep(p(-edge / 2.0, -edge / 2.0, 0.0), edge, height, 3)?;
    // The pyramid's x, y and z axes go to (−1, 1, 0)/√2, (−1, −1, 2)/√6 and (1, 1, 1)/√3, then
    // each row is stretched by its half side.
    let (r2, r6, r3, t) = (2f64.sqrt(), 6f64.sqrt(), 3f64.sqrt(), -1.0 / 3.0);
    let map = AffineTransform::new([
        -a / r2, -a / r6, a / r3, a * t,
         b / r2, -b / r6, b / r3, b * t,
         0.0,  2.0 * c / r6, c / r3, c * t,
         0.0,     0.0,    0.0,    1.0,
    ])?;
    let disphenoid = transform_brep(&pyramid, map, false)?;
    Ok(parallel(&disphenoid, growth)?)
}
