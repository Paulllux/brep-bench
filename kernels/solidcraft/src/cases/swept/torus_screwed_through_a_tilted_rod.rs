//! `swept/torus-screwed-through-rod` turned rigidly about the origin so that the rod's axis is w =
//! (1, 2, 2)/3: the point that case puts at (x, y, z) is here at x·u + y·v + z·w, with u = (2, −2,
//! 1)/3 and v = (2, 1, −2)/3.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: as in that
//! case, it takes a torus along a screw only about its own axis, and the leaning torus touches the
//! groove's wall along none of its circles. What it lacks computed here would be geometry made
//! outside the kernel.
use super::torus_screwed_through_rod::wheel;
use crate::shared::solid_sweep::frame;
use crate::solids::*;

pub fn build() -> R<Body> {
    let w = [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];
    let tilt = frame([2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0], [2.0 / 3.0, 1.0 / 3.0, -2.0 / 3.0], w);
    let rod = solidcraft_kernel::transform_matrix(&zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?, tilt)?;
    let (from, to, per_turn) = (-108.0, 348.0, 30.0);
    let start = solidcraft_kernel::transform_matrix(&at_turn(&wheel()?, per_turn, from)?, tilt)?;
    let screw = SolidMotion::Screw {
        point: Vec3::ZERO,
        axis: v3(w[0], w[1], w[2]),
        angle: (to - from).to_radians(),
        rise: per_turn * (to - from) / 360.0,
    };
    cut(&rod, &solidcraft_kernel::swept_volume(&start, &screw)?)
}
