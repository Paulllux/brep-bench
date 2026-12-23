//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a domed mill swung about the z axis from −140° to +30°: about the vertical
//! line through (10, 0), a cylinder of radius 1 up to z = 3, ended below by the cap of the sphere
//! of radius 2 about (10, 0, 1.2), which meets the cylinder at z = 1.2 − √3.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! mill, its half section revolved, passes through under the turn.
use super::drum_swung_partway_into_ring_sector::{START, STOP, ring_sector};
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_6};

pub fn build() -> R<Body> {
    let line = |a: (f64, f64), b: (f64, f64)| Seg2::Line { a: v2(a.0, a.1), b: v2(b.0, b.1) };
    let rim = 1.2 - 3f64.sqrt(); // where the cap meets the cylinder, 30° off the cap's axis
    let half = vec![
        Seg2::Arc { center: v2(10.0, 1.2), radius: 2.0, start: -FRAC_PI_2, sweep: FRAC_PI_6 },
        line((11.0, rim), (11.0, 3.0)),
        line((11.0, 3.0), (10.0, 3.0)),
        line((10.0, 3.0), (10.0, -0.8)),
    ];
    let mill = revolve_upright(10.0, Region2 { outer: Loop2 { segs: half }, holes: vec![] })?;
    cut(&ring_sector()?, &swung(&mill, START, STOP)?)
}
