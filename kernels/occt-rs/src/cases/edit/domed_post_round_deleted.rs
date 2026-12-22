use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::TAU;

pub fn build() -> Result<Shape, Refusal> {
    // Exact axisymmetric domed post: cylinder (r = 4, z in [0, 6]) + ball (center (0,0,3), R = 5)
    // with rim rounded to radius 1: fillet torus center at r = 3, z = 3 + sqrt(7), tube r = 1.
    let s7 = 7.0_f64.sqrt();
    let zc = 3.0 + s7;
    let r = revolve_meridian(
        &[
            MeridianSeg::Line((0.0, 0.0), (4.0, 0.0)),
            MeridianSeg::Line((4.0, 0.0), (4.0, zc)),
            MeridianSeg::Arc {
                center: (3.0, zc),
                radius: 1.0,
                start: (4.0, zc),
                end: (3.75, 3.0 + 1.25 * s7),
                ccw: true,
            },
            MeridianSeg::Arc {
                center: (0.0, 3.0),
                radius: 5.0,
                start: (3.75, 3.0 + 1.25 * s7),
                end: (0.0, 8.0),
                ccw: true,
            },
            MeridianSeg::Line((0.0, 8.0), (0.0, 0.0)),
        ],
        TAU,
    )?;
    let round = nearest_face(&r, Pnt::new(0.0, -3.9426028923173684, 5.979667149854743))?;
    defeature(&r, &[round])
}
