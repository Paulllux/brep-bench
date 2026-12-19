//! The ball of radius `radius` about the origin below the plane `height` above its lowest point,
//! z = `height` − `radius`, shelled inward to a wall `thickness` thick, open at its flat face. Its
//! numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`shell/sphere-open-at-a-cap`).
use crate::params::param;
use crate::sketch::{faces_through, ball_below};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (radius, height) = (param("radius", 5.), param("height", 8.));
    let thickness = param("thickness", 1.);
    let cut = height - radius;
    let body = ball_below([0., 0., 0.], radius, cut)?;
    // the flat face, by a point of it: a quarter of its radius along x and along y
    let rim = (height * (2. * radius - height)).sqrt();
    let open = faces_through(&body, &[[rim / 4., rim / 4., cut]])?;
    Ok(shelled(&body, &open, thickness, Side::In, Join::Round)?)
}
