use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, GeomCurve, Plane, Surface};
use occt_gp::{gp, Ax2, Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::f64::consts::PI;
use std::sync::Arc;

const LOBES: usize = 6;
const PITCH: f64 = 40.0;
const LOBE: f64 = 8.0;
const HOLLOW: f64 = 30.0;
const THICKNESS: f64 = 12.0;
const ROUND: f64 = 1.0;

fn edges_at_height(solid: &Shape, z: f64) -> Result<Vec<Edge>, Refusal> {
    let mut out = Vec::new();
    for edge in all_edges(solid) {
        let (Some(c), a, b) = bt::curve_transformed(&edge)? else {
            continue;
        };
        let mut ok = true;
        for k in 0..=8 {
            let t = a + (b - a) * (k as f64) / 8.0;
            if (c.value(t)?.z() - z).abs() >= 1e-7 {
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


fn arc(cx: f64, cy: f64, radius: f64, a: f64, b: f64) -> Result<Edge, Refusal> {
    let circ = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_dir(Pnt::new(cx, cy, 0.0), gp::DZ),
        radius,
    )?));
    Ok(MakeEdge::curve_params(&circ, a, b)?.edge()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let reach = 20.0 * 3.0_f64.sqrt() + 6.0 * 29.0_f64.sqrt();
    let turn = 2.0 * PI / (LOBES as f64);
    let half = (reach * (turn / 2.0).sin()).atan2(reach * (turn / 2.0).cos() - PITCH);
    let mut edges = Vec::with_capacity(2 * LOBES);
    for k in 0..LOBES {
        let t = (k as f64) * turn;
        edges.push(arc(PITCH * t.cos(), PITCH * t.sin(), LOBE, t - half, t + half)?);
        let h = t + turn / 2.0;
        edges.push(arc(
            reach * h.cos(),
            reach * h.sin(),
            HOLLOW,
            t + turn - half + PI,
            t + half + PI,
        )?);
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let plate = extrude(face.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;
    let mut rims = edges_at_height(&plate, THICKNESS)?;
    rims.extend(edges_at_height(&plate, 0.0)?);
    if rims.len() != 4 * LOBES {
        return Err(Refusal(format!("{} edges in the two rims", rims.len())));
    }
    fillet_edges(&plate, &rims, ROUND)
}
