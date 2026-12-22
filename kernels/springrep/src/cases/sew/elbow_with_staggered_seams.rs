//! Sew the sixteen torus patches and two annuli with independent seam angles.
use crate::{
    params::param,
    shared::{
        e,
        swept::{axial, level},
    },
};
use springrep::{
    geom::{Circle, Curve, Surface, Torus},
    math::Frame,
    sew::{Piece, Span, sew},
    topo::Brep,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, TAU};

fn section(u: f64, q: f64, a: f64, b: f64) -> Span {
    let mut frame = axial(u);
    frame.origin = frame.x * 20.;
    Span::new(Curve::Circle(Circle { frame, radius: q }), a, b)
}

pub fn build() -> Result<Brep, String> {
    let phi = TAU - param("gap", 0.001);
    let mut pieces = Vec::new();
    for q in [3., 4.] {
        let surface = Surface::Torus(Torus {
            frame: Frame::WORLD,
            major: 20.,
            minor: q,
        });
        let parallel = |v: f64, a, b| {
            Span::new(
                Curve::Circle(Circle {
                    frame: level(q * v.sin(), 0.),
                    radius: 20. + q * v.cos(),
                }),
                a,
                b,
            )
        };
        for (a, b, start) in [(0., phi / 2., 0.), (phi / 2., phi, FRAC_PI_4)] {
            for j in 0..4 {
                let v = start + j as f64 * FRAC_PI_2;
                let w = v + FRAC_PI_2;
                let boundary = vec![
                    parallel(v, a, b),
                    section(b, q, v, w),
                    parallel(w, b, a),
                    section(a, q, w, v),
                ];
                pieces.push(Piece::bounded(surface.clone(), vec![boundary], "tube"));
            }
        }
    }
    for u in [0., phi] {
        let t = FRAC_PI_8;
        pieces.push(
            Piece::planar(
                vec![
                    vec![section(u, 4., t, t + TAU)],
                    vec![section(u, 3., t + TAU, t)],
                ],
                "rim",
            )
            .map_err(e)?,
        );
    }
    sew(&pieces, 0., "elbow").map_err(e)
}
