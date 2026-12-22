//! A normal disk swept along an exact rational sextic trefoil.
use crate::shared::e;
use springrep::{
    geom::{Curve, NurbsCurve},
    math::{Frame, Vec2, Vec3},
    profile::Profile,
    sweep::along_curve,
    topo::Brep,
};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    // Cube a rational circular arc in homogeneous coordinates. For
    // Z = X+iY = W exp(it), Z²W gives the second harmonic and Z³ the third.
    let mut ctrl = Vec::new();
    let mut weights = Vec::new();
    let mut knots = vec![0.; 7];
    // A quarter turn of the third harmonic per span keeps the weights positive.
    const SPANS: usize = 12;
    let half = TAU / (2 * SPANS) as f64;
    for span in 0..SPANS {
        let mut numer = [Vec3::ZERO; 7];
        let mut denom = [0.; 7];
        let arc = [0, 1, 2].map(|i| {
            let (y, x) = ((2 * span + i) as f64 * half).sin_cos();
            (x, y, if i == 1 { half.cos() } else { 1. })
        });
        for (i, (x, y, w)) in arc.into_iter().enumerate() {
            for (j, (a, b, v)) in arc.into_iter().enumerate() {
                let (re, im) = (x * a - y * b, x * b + y * a);
                for (k, (c, d, u)) in arc.into_iter().enumerate() {
                    let n = i + j + k;
                    // Bernstein product: choose(2,i) choose(2,j) choose(2,k) / choose(6,n).
                    let choose = [1., 2., 1.];
                    let f = choose[i] * choose[j] * choose[k] / [1., 6., 15., 20., 15., 6., 1.][n];
                    numer[n] += Vec3::new(40. * re * u, 40. * im * u, 30. * (re * c - im * d)) * f;
                    denom[n] += (5. * w * v * u - 3. * (im * c + re * d)) * f;
                }
            }
        }
        for i in usize::from(span > 0)..7 {
            ctrl.push(numer[i] / denom[i]);
            weights.push(denom[i]);
        }
        knots.extend([span as f64 + 1.; 6]);
    }
    knots.push(SPANS as f64);
    let path = Curve::Nurbs(Box::new(
        NurbsCurve::new(6, knots, ctrl, Some(weights)).map_err(e)?,
    ));
    let (p, tangent) = path.d1(0.);
    let sketch = Frame::from_axis(p, tangent).map_err(e)?;
    along_curve(
        &Profile::circle(Vec2::ZERO, 2.),
        &sketch,
        &path,
        (0., SPANS as f64),
        0.,
        "pipe",
    )
    .map_err(e)
}
