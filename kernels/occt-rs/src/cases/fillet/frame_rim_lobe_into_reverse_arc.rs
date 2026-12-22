use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, GeomCurve, Plane, Surface};
use occt_gp::{gp, Ax2, Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::sync::Arc;

const HEIGHT: f64 = 10.0;
const ROUND: f64 = 2.0;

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


fn line_edge(a: (f64, f64), b: (f64, f64)) -> Result<Edge, Refusal> {
    Ok(MakeEdge::from_points(&Pnt::new(a.0, a.1, 0.0), &Pnt::new(b.0, b.1, 0.0))?
        .edge()?
        .clone())
}

fn arc_edge(c: (f64, f64), r: f64, deg_a: f64, deg_b: f64) -> Result<Edge, Refusal> {
    let circ = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_dir(Pnt::new(c.0, c.1, 0.0), gp::DZ),
        r,
    )?));
    let u0 = deg_a.min(deg_b).to_radians();
    let u1 = deg_a.max(deg_b).to_radians();
    Ok(MakeEdge::curve_params(&circ, u0, u1)?.edge()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let edges = [
        line_edge((5.0, 0.0), (30.0, 0.0))?,
        arc_edge((30.0, -5.0), 5.0, 90.0, 0.0)?,
        arc_edge((45.0, -5.0), 10.0, 180.0, 360.0)?,
        line_edge((55.0, -5.0), (55.0, 0.0))?,
        arc_edge((60.0, 0.0), 5.0, 180.0, 90.0)?,
        line_edge((60.0, 5.0), (75.0, 5.0))?,
        arc_edge((75.0, 10.0), 5.0, -90.0, 0.0)?,
        line_edge((80.0, 10.0), (80.0, 35.0))?,
        arc_edge((75.0, 35.0), 5.0, 0.0, 90.0)?,
        line_edge((75.0, 40.0), (5.0, 40.0))?,
        arc_edge((5.0, 35.0), 5.0, 90.0, 180.0)?,
        line_edge((0.0, 35.0), (0.0, 5.0))?,
        arc_edge((5.0, 5.0), 5.0, 180.0, 270.0)?,
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let block = extrude(face.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let top = edges_at_height(&block, HEIGHT)?;
    if top.is_empty() {
        return Err("no edges on top rim".into());
    }
    fillet_edges(&block, &top, ROUND)
}
