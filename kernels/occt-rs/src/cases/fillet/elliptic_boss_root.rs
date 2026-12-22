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
const PLATE: f64 = 4.0;
const TOP: f64 = 10.0;
const RADIUS: f64 = 2.0;

fn is_line(edge: &Edge) -> Result<bool, Refusal> {
    let (Some(c), _, _) = bt::curve_transformed(edge)? else {
        return Ok(false);
    };
    let mut cur = c.as_ref();
    while let Curve::Trimmed(t) = cur {
        cur = t.basis_curve().as_ref();
    }
    Ok(matches!(cur, Curve::Line(_)))
}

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


pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(-20.0, -15.0, 0.0), Pnt::new(20.0, 15.0, PLATE))?;
    let ax = Ax2::new(Pnt::new(0.0, 0.0, 1.0), gp::DZ, gp::DX)?;
    let el = Arc::new(Curve::Ellipse(Ellipse::new(ax, MAJOR, MINOR)?));
    let edge = MakeEdge::curve(&el)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 1.0), gp::DZ)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let boss = extrude(face.as_shape(), Vec3::new(0.0, 0.0, TOP - 1.0))?;
    let joined = fuse(&plate, &boss)?;
    let mut root = Vec::new();
    for e in edges_at_height(&joined, PLATE)? {
        if !is_line(&e)? {
            root.push(e);
        }
    }
    fillet_edges(&joined, &root, RADIUS)
}
