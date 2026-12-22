use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_topo::{Face, Shape};
use std::f64::consts::{PI, TAU};

pub fn build() -> Result<Shape, Refusal> {
    // Exact axisymmetric domed post with cap & round split across seam at 1.5 rad (two round faces).
    let s7 = 7.0_f64.sqrt();
    let zc = 3.0 + s7;
    let segs = [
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
    ];
    let sec1 = revolve_meridian(&segs, 1.5)?;
    let sec2 = rotate(
        &revolve_meridian(&segs, TAU - 1.5)?,
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ),
        1.5,
    )?;
    let r = fuse(&sec1, &sec2)?;
    let mut faces: Vec<Face> = Vec::new();
    for k in 0..8 {
        let t = 0.1 + (k as f64) * PI / 4.0;
        let f = nearest_face(
            &r,
            Pnt::new(
                3.9426028923173684 * t.cos(),
                3.9426028923173684 * t.sin(),
                5.979667149854743,
            ),
        )?;
        if !faces.iter().any(|g| g.as_shape().is_same(f.as_shape())) {
            faces.push(f);
        }
    }
    defeature(&r, &faces)
}
