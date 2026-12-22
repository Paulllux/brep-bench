use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::TAU;

pub fn build() -> Result<Shape, Refusal> {
    // Exact axisymmetric hemisphere (R = 5, z >= 0) with rim rounded to radius 1:
    // fillet torus center at r = sqrt(15), z = 1, tube radius 1.
    let rc = 15.0_f64.sqrt();
    let solid = revolve_meridian(
        &[
            MeridianSeg::Line((0.0, 0.0), (rc, 0.0)),
            MeridianSeg::Arc {
                center: (rc, 1.0),
                radius: 1.0,
                start: (rc, 0.0),
                end: (1.25 * rc, 1.25),
                ccw: true,
            },
            MeridianSeg::Arc {
                center: (0.0, 0.0),
                radius: 5.0,
                start: (1.25 * rc, 1.25),
                end: (0.0, 5.0),
                ccw: true,
            },
            MeridianSeg::Line((0.0, 5.0), (0.0, 0.0)),
        ],
        TAU,
    )?;
    let round = nearest_face(&solid, Pnt::new(0.0, -4.620983133994804, 0.3363010339995828))?;
    defeature(&solid, &[round])
}
