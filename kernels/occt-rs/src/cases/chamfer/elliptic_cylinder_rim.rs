use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Curve, Ellipse, GeomCurve, Plane, Surface};
use occt_gp::{gp, Ax2, Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::sync::Arc;

const MAJOR: f64 = 10.0;
const MINOR: f64 = 6.0;
const HEIGHT: f64 = 8.0;
const DISTANCE: f64 = 2.0;
const TOLERANCE: f64 = 1e-7;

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
    let ax = Ax2::new(Pnt::new(0.0, 0.0, 0.0), gp::DZ, gp::DX)?;
    let el = Arc::new(Curve::Ellipse(Ellipse::new(ax, MAJOR, MINOR)?));
    let edge = MakeEdge::curve(&el)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let cyl = extrude(face.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let rim = edges_at_height(&cyl, HEIGHT)?;
    chamfer_edges(&cyl, &rim, DISTANCE)
}
