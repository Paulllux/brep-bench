use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, Plane, Surface};
use occt_gp::{Ax3, Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const LENGTH: f64 = 10.0;
const THICKNESS: f64 = 1.0;

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

fn offset_pt_and_deriv(t: f64, d: f64) -> (Pnt, (f64, f64)) {
    let s = (1.0 + t * t / 16.0).sqrt();
    let px = t - d * (t / 4.0) / s;
    let pz = t * t / 8.0 + d / s;
    let scale = 1.0 - d / (4.0 * s * s * s);
    (Pnt::new(px, 0.0, pz), (scale, scale * t / 4.0))
}

fn offset_parabola_bspline(d: f64, n_segs: usize) -> Result<BSplineCurve, Refusal> {
    let t0 = -4.0;
    let t1 = 4.0;
    let dt = (t1 - t0) / (n_segs as f64);
    let mut poles = Vec::with_capacity(3 * n_segs + 1);
    for i in 0..n_segs {
        let ta = t0 + (i as f64) * dt;
        let tb = t0 + ((i + 1) as f64) * dt;
        let (pa, da) = offset_pt_and_deriv(ta, d);
        let (pb, db) = offset_pt_and_deriv(tb, d);
        poles.push(pa);
        poles.push(Pnt::new(
            pa.x() + (dt / 3.0) * da.0,
            0.0,
            pa.z() + (dt / 3.0) * da.1,
        ));
        poles.push(Pnt::new(
            pb.x() - (dt / 3.0) * db.0,
            0.0,
            pb.z() - (dt / 3.0) * db.1,
        ));
    }
    poles.push(offset_pt_and_deriv(t1, d).0);

    let knots: Vec<f64> = (0..=n_segs).map(|i| i as f64).collect();
    let mut mults = vec![3i32; n_segs + 1];
    mults[0] = 4;
    mults[n_segs] = 4;
    Ok(BSplineCurve::new(poles, knots, mults, 3, false)?)
}

pub fn build() -> Result<Shape, Refusal> {
    let bottom_bs = BSplineCurve::new(
        vec![
            Pnt::new(-4.0, 0.0, 2.0),
            Pnt::new(0.0, 0.0, -2.0),
            Pnt::new(4.0, 0.0, 2.0),
        ],
        vec![0.0, 1.0],
        vec![3, 3],
        2,
        false,
    )?;
    let top_bs = offset_parabola_bspline(THICKNESS, 64)?;

    let p_right_top = offset_pt_and_deriv(4.0, THICKNESS).0;
    let p_left_top = offset_pt_and_deriv(-4.0, THICKNESS).0;

    let bottom_c = Arc::new(Curve::BSpline(bottom_bs));
    let top_c = Arc::new(Curve::BSpline(top_bs));

    let edges = [
        MakeEdge::curve(&bottom_c)?.edge()?.clone(),
        MakeEdge::from_points(&Pnt::new(4.0, 0.0, 2.0), &p_right_top)?
            .edge()?
            .clone(),
        MakeEdge::curve(&top_c)?.edge()?.clone(),
        MakeEdge::from_points(&p_left_top, &Pnt::new(-4.0, 0.0, 2.0))?
            .edge()?
            .clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, 0.0),
        ny,
        Dir::DX,
    )?)));
    let section = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let solid = extrude(section.as_shape(), Vec3::new(0.0, LENGTH, 0.0))?;
    Ok(ensure_positive_volume(solid))
}
