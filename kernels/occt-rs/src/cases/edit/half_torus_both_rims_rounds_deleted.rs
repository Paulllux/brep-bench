use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::{SQRT_2, TAU};

pub fn build() -> Result<Shape, Refusal> {
    // Exact half-torus (R = 6, r = 2, z >= 0) with both rims rounded to radius 0.5:
    // outer round torus at r = 6 + sqrt(2), z = 0.5; inner round torus at r = 6 - sqrt(2), z = 0.5.
    let rc_out = 6.0 + SQRT_2;
    let rc_in = 6.0 - SQRT_2;
    let rt_out = 6.0 + (4.0 / 3.0) * SQRT_2;
    let rt_in = 6.0 - (4.0 / 3.0) * SQRT_2;
    let zt = 2.0 / 3.0;
    let solid = revolve_meridian(
        &[
            MeridianSeg::Line((rc_in, 0.0), (rc_out, 0.0)),
            MeridianSeg::Arc {
                center: (rc_out, 0.5),
                radius: 0.5,
                start: (rc_out, 0.0),
                end: (rt_out, zt),
                ccw: true,
            },
            MeridianSeg::Arc {
                center: (6.0, 0.0),
                radius: 2.0,
                start: (rt_out, zt),
                end: (rt_in, zt),
                ccw: true,
            },
            MeridianSeg::Arc {
                center: (rc_in, 0.5),
                radius: 0.5,
                start: (rt_in, zt),
                end: (rc_in, 0.0),
                ccw: true,
            },
        ],
        TAU,
    )?;
    let f1 = nearest_face(&solid, Pnt::new(0.0, -7.794515558701765, 0.1753919415842729))?;
    let f2 = nearest_face(&solid, Pnt::new(0.0, -4.205484441298235, 0.1753919415842729))?;
    defeature(&solid, &[f1, f2])
}
