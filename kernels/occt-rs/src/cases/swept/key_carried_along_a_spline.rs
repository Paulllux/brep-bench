//! A square key carried along a spline.

use crate::helpers::box_corners;
use crate::sweep::{cut_all, found_faces, leads, moved, piped, plane, split, united, SplitCut};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_geom::{BezierCurve, Curve, GeomCurve, HCurve};
use occt_gp::{gp, Ax3, Dir, Pnt, Trsf, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const CONTROL: [(f64, f64); 4] = [(0.0, 0.0), (10.0, 0.0), (20.0, 20.0), (30.0, 20.0)];

fn frame(curve: &BezierCurve, t: f64) -> Result<(Trsf, Pnt, Vec3), Refusal> {
    let d1 = curve.d1(t)?;
    let mut trsf = Trsf::new();
    trsf.set_displacement(
        &Ax3::from_ax2(&gp::XOY),
        &Ax3::new(d1.p, gp::DZ, Dir::from_vec(d1.d1)?)?,
    );
    Ok((trsf, d1.p, d1.d1))
}

fn inflection_knots(curve: &BezierCurve) -> Result<Vec<f64>, Refusal> {
    let mut knots = vec![0.0];
    let steps = 64;
    let mut prev_t = 0.0;
    let prev_d2 = curve.d2(prev_t)?;
    let mut prev_k = prev_d2.d1.crossed(&prev_d2.d2).z();

    for i in 1..=steps {
        let cur_t = i as f64 / steps as f64;
        let cur_d2 = curve.d2(cur_t)?;
        let cur_k = cur_d2.d1.crossed(&cur_d2.d2).z();
        if prev_k == 0.0 && prev_t > 0.0 && prev_t < 1.0 {
            knots.push(prev_t);
        } else if prev_k * cur_k < 0.0 {
            let mut a = prev_t;
            let mut b = cur_t;
            let mut fa = prev_k;
            for _ in 0..64 {
                let mid = 0.5 * (a + b);
                let dm = curve.d2(mid)?;
                let fm = dm.d1.crossed(&dm.d2).z();
                if fa * fm <= 0.0 {
                    b = mid;
                } else {
                    a = mid;
                    fa = fm;
                }
            }
            knots.push(0.5 * (a + b));
        }
        prev_t = cur_t;
        prev_k = cur_k;
    }
    knots.push(1.0);
    Ok(knots)
}

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CONTROL.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let curve = BezierCurve::new(poles)?;
    let knots = inflection_knots(&curve)?;
    let key = box_corners(Pnt::new(-1.5, -0.8, -1.5), Pnt::new(1.5, 0.8, 2.5))?;
    let mut pieces = vec![key.clone()];

    for w in knots.windows(2) {
        let (t0, t1) = (w[0], w[1]);
        let (to_t0, at, along) = frame(&curve, t0)?;
        let (to_t1, _, _) = frame(&curve, t1)?;
        let start = moved(&key, &to_t0)?;
        let mid = curve.d2(0.5 * (t0 + t1))?;
        let turning = mid.d1.crossed(&mid.d2).z() / mid.d1.square_magnitude();

        let velocity = move |q: Pnt| {
            along.added(&Vec3::new(0.0, 0.0, turning).crossed(&Vec3::from_points(&at, &q)))
        };
        let split_plane = SplitCut::from(plane(at.coord(), along.coord())?);
        let mut faces = Vec::new();
        for f in split(&start, &[split_plane])? {
            if leads(&f, &velocity)? > 0 {
                faces.push(f);
            }
        }

        let mut span = BezierCurve::new(curve.poles().to_vec())?;
        span.segment(t0, t1)?;
        let hcurve: HCurve = Arc::new(Curve::Bezier(span));
        let edge = MakeEdge::curve(&hcurve)?.edge()?.clone();
        let spine = MakeWire::from_edges(&[edge])?.wire()?.clone();
        let onward = to_t1.multiplied(&to_t0.inverted()?);

        let mut sheets = Vec::with_capacity(faces.len());
        for f in &faces {
            let end_faces = found_faces(&moved(f.as_shape(), &onward)?);
            sheets.push(piped(&spine, std::slice::from_ref(f), &end_faces)?);
        }
        pieces.push(united(&sheets)?);
    }

    let block = box_corners(Pnt::new(-6.0, -6.0, -8.0), Pnt::new(36.0, 26.0, 0.0))?;
    cut_all(&block, &pieces)
}
