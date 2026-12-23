//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a bull-nose
//! mill slid without turning straight down by 8: about the axis from c = (0, 0, 4) along a = (sin
//! 30°, 0, cos 30°), a cylinder of radius 2 from c to 3 along, its end corner at c rounded to
//! radius 0.5.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! torus slid along its axis or square to it, whose silhouettes are circles and lines; on the
//! mill's rounded corner, a quarter torus slid aslant, the outline is the curve where the torus's
//! normal is level, none of its circles. What it lacks computed here would be geometry made outside
//! the kernel.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn build() -> R<Body> {
    let stock = block((-8.0, -8.0, -8.0), (8.0, 8.0, 0.0))?;
    let (s30, c30) = 30f64.to_radians().sin_cos();
    // the mill's half section, out from its axis and along it from the middle of its flat end
    let plane = Plane { origin: v3(0.0, 0.0, 4.0), x: v3(c30, 0.0, -s30), y: v3(s30, 0.0, c30) };
    let half = vec![
        Seg2::Line { a: v2(0.0, 0.0), b: v2(1.5, 0.0) },
        Seg2::Arc { center: v2(1.5, 0.5), radius: 0.5, start: -FRAC_PI_2, sweep: FRAC_PI_2 },
        Seg2::Line { a: v2(2.0, 0.5), b: v2(2.0, 3.0) },
        Seg2::Line { a: v2(2.0, 3.0), b: v2(0.0, 3.0) },
        Seg2::Line { a: v2(0.0, 3.0), b: v2(0.0, 0.0) },
    ];
    let half = Region2 { outer: Loop2 { segs: half }, holes: vec![] };
    let mill = one(solidcraft_kernel::revolve(&plane, &[half], Vec2::ZERO, Vec2::Y, TAU)?)?;
    cut(&stock, &slid(&mill, v3(0.0, 0.0, -8.0))?)
}
