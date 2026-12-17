//! The L plate from z = 0 to z = 12 on the hexagon (0, 0), (60, 0), (60, 20), (20, 20), (20, 40),
//! (0, 40), all six corners of its outline rounded to radius 5; the rim of its top, twelve edges
//! each tangent to the next, chamfered by 2 on both faces.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_PI_2, PI};

pub fn build() -> R<Body> {
    let line = |a: (f64, f64), b: (f64, f64)| Seg2::Line { a: v2(a.0, a.1), b: v2(b.0, b.1) };
    let arc = |c: (f64, f64), start: f64, sweep: f64| Seg2::Arc { center: v2(c.0, c.1), radius: 5.0, start, sweep };
    // the L, anticlockwise, its inside corner at (20, 20) rounded clockwise
    let ell = Loop2 {
        segs: vec![
            line((5.0, 0.0), (55.0, 0.0)),
            arc((55.0, 5.0), -FRAC_PI_2, FRAC_PI_2),
            line((60.0, 5.0), (60.0, 15.0)),
            arc((55.0, 15.0), 0.0, FRAC_PI_2),
            line((55.0, 20.0), (25.0, 20.0)),
            arc((25.0, 25.0), -FRAC_PI_2, -FRAC_PI_2),
            line((20.0, 25.0), (20.0, 35.0)),
            arc((15.0, 35.0), 0.0, FRAC_PI_2),
            line((15.0, 40.0), (5.0, 40.0)),
            arc((5.0, 35.0), FRAC_PI_2, FRAC_PI_2),
            line((0.0, 35.0), (0.0, 5.0)),
            arc((5.0, 5.0), PI, FRAC_PI_2),
        ],
    };
    let plate = extrude(&Plane::XY, Region2 { outer: ell, holes: vec![] }, 0.0, 12.0)?;
    // the top rim, picked on its south side and followed all round
    let rim = solidcraft_kernel::tangent_chain(&plate, &[v3(30.0, 0.0, 12.0)])?;
    solidcraft_kernel::chamfer(&plate, &rim, 2.0)
}
