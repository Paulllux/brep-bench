//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, grooved by the wheel of
//! `swept/v-wheel-screwed-through-rod` turned once about the z axis, its own axis here the line
//! through (14, 0, 10) along (0, sin 20°, cos 20°).
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! turn short of a whole one. Nor would two half turns do: the wheel's axis is skew to the turn's,
//! which it refuses too, its flanks touching their sweep along none of their circles. What it lacks
//! computed here would be geometry made outside the kernel.
use super::v_wheel_screwed_through_rod::wheel;
use crate::solids::*;

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    let (s20, c20) = 20f64.to_radians().sin_cos();
    let wheel = wheel(v3(14.0, 0.0, 10.0), v3(0.0, s20, c20))?;
    cut(&rod, &swung(&wheel, 0.0, 360.0)?)
}
