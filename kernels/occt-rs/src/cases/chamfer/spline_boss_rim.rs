use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, GeomCurve, Plane, Surface};
use occt_gp::{gp, Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::sync::Arc;

const HEIGHT: f64 = 6.0;
const DISTANCE: f64 = 1.0;
const TOLERANCE: f64 = 1e-7;

const BEAN: [(f64, f64); 8] = [
    (-10.0, -5.0),
    (0.0, -7.0),
    (10.0, -5.0),
    (12.0, 4.0),
    (4.0, 7.0),
    (0.0, 3.0),
    (-4.0, 7.0),
    (-12.0, 4.0),
];

fn edges_at_height(solid: &Shape, z: f64) -> Result<Vec<Edge>, Refusal> {
    let mut out = Vec::new();
    for edge in all_edges(solid) {
        let (Some(c), a, b) = bt::curve_transformed(&edge)? else {
            continue;
        };
        let mut ok = true;
        for k in 0..=8 {
            let t = a + (b - a) * (k as f64) / 8.0;
            if (c.value(t)?.z() - z).abs() >= TOLERANCE {
                ok = false;
                break;
            }
        }
        if ok {
            out.push(edge);
        }
    }
    Ok(out)
}

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = BEAN.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let knots: Vec<f64> = (0..=BEAN.len()).map(|i| i as f64).collect();
    let mults = vec![1i32; BEAN.len() + 1];
    let curve = Arc::new(Curve::BSpline(BSplineCurve::new(poles, knots, mults, 3, true)?));
    let edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let bean = extrude(face.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let rim = edges_at_height(&bean, HEIGHT)?;
    chamfer_edges(&bean, &rim, DISTANCE)
}
