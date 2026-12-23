//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a bull-nose mill swung about the z axis from −140° to +30°: about the
//! vertical line through (10, 0) from z = −0.5 to 0.5, a cylinder of radius 1 whose bottom corner
//! is rounded to radius 0.3, the round's tube centred on the circle of radius 0.7 at z = −0.2.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! mill, its half section revolved, passes through under the turn.
use super::drum_swung_partway_into_ring_sector::{START, STOP, ring_sector};
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::FRAC_PI_2;

pub fn build() -> R<Body> {
    let line = |a: (f64, f64), b: (f64, f64)| Seg2::Line { a: v2(a.0, a.1), b: v2(b.0, b.1) };
    let half = vec![
        line((10.0, -0.5), (10.7, -0.5)),
        Seg2::Arc { center: v2(10.7, -0.2), radius: 0.3, start: -FRAC_PI_2, sweep: FRAC_PI_2 },
        line((11.0, -0.2), (11.0, 0.5)),
        line((11.0, 0.5), (10.0, 0.5)),
        line((10.0, 0.5), (10.0, -0.5)),
    ];
    let mill = revolve_upright(10.0, Region2 { outer: Loop2 { segs: half }, holes: vec![] })?;
    cut(&ring_sector()?, &swung(&mill, START, STOP)?)
}
