//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along the screw about the z axis that rises 6 a turn, from a turn of −90° to one of 1350°. The
//! bar's section at x = 12 is the slot of radius 1 about the segment from (12, −1.5, 0) to (12,
//! 1.5, 0), carried along −x to x = 4 and drafted 3° inward.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! cylinder, cone or torus along a screw only about its own axis (a cylinder also about one
//! parallel to it), where the contact is lines or circles; the bar's half-conical ends, whose axes
//! run across the screw's, meet the screw square-on along space curves, in no plane. What it lacks
//! computed here would be geometry made outside the kernel.
use crate::solids::*;
use solidcore_record::Seg2;
use solidcraft_kernel::{DraftCorner, extrude_tapered};
use std::f64::consts::{FRAC_PI_2, PI};

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    // the slot, in (y, z), on the plane x = 12, extruded against its normal; a taper that shrinks
    // the section is negative, and the slot has no sharp corner for the corner rule to close
    let slot = vec![
        Seg2::Line { a: v2(-1.5, -1.0), b: v2(1.5, -1.0) },
        Seg2::Arc { center: v2(1.5, 0.0), radius: 1.0, start: -FRAC_PI_2, sweep: PI },
        Seg2::Line { a: v2(1.5, 1.0), b: v2(-1.5, 1.0) },
        Seg2::Arc { center: v2(-1.5, 0.0), radius: 1.0, start: FRAC_PI_2, sweep: PI },
    ];
    let slot = Region2 { outer: Loop2 { segs: slot }, holes: vec![] };
    let plane = Plane { origin: v3(12.0, 0.0, 0.0), x: Vec3::Y, y: Vec3::Z };
    let bar = extrude_tapered(&plane, &slot, 8.0, -1.0, -3f64.to_radians(), DraftCorner::default())?;
    cut(&rod, &screwed_z(&bar, 6.0, -90.0, 1350.0)?)
}
