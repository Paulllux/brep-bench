use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::TAU;

pub fn build() -> Result<Shape, Refusal> {
    // Exact axisymmetric plate (r = 8, z in [-2, 0]) + ball (center (0,0,1), R = 3)
    // with concave root rounded to radius 1: fillet torus center at r = 4, z = 1, tube r = 1.
    let solid = revolve_meridian(
        &[
            MeridianSeg::Line((0.0, -2.0), (8.0, -2.0)),
            MeridianSeg::Line((8.0, -2.0), (8.0, 0.0)),
            MeridianSeg::Line((8.0, 0.0), (4.0, 0.0)),
            MeridianSeg::Arc {
                center: (4.0, 1.0),
                radius: 1.0,
                start: (4.0, 0.0),
                end: (3.0, 1.0),
                ccw: false,
            },
            MeridianSeg::Arc {
                center: (0.0, 1.0),
                radius: 3.0,
                start: (3.0, 1.0),
                end: (0.0, 4.0),
                ccw: true,
            },
            MeridianSeg::Line((0.0, 4.0), (0.0, -2.0)),
        ],
        TAU,
    )?;
    let face = nearest_face(&solid, Pnt::new(0.0, -3.2393960073426595, 0.3507838831685456))?;
    defeature(&solid, &[face])
}
