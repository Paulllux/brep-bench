use crate::helpers::*;
use crate::Refusal;
use occt_geom::GeomCurve;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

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
    let shaft = cylinder_z(10.0, 30.0)?;
    let keep = box_corners(Pnt::new(-20.0, -20.0, -1.0), Pnt::new(20.0, 7.0, 31.0))?;
    let d = common(&shaft, &keep)?;
    let rim = edges_at_height(&d, 30.0)?;
    chamfer_edges(&d, &rim, 2.0)
}
