use crate::helpers::*;
use crate::Refusal;
use occt_geom::GeomCurve;
use occt_gp::{Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const HEIGHT: f64 = 12.0;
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
    let corners = [
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(60.0, 0.0, 0.0),
        Pnt::new(60.0, 20.0, 0.0),
        Pnt::new(20.0, 20.0, 0.0),
        Pnt::new(20.0, 40.0, 0.0),
        Pnt::new(0.0, 40.0, 0.0),
    ];
    let face = polygon_face(&corners)?;
    let sharp = extrude(face.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let upright: Vec<_> = all_edges(&sharp)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|p| (p.z() - HEIGHT / 2.0).abs() < TOLERANCE))
        .collect();
    let plate = fillet_edges(&sharp, &upright, 5.0)?;
    let top = edges_at_height(&plate, HEIGHT)?;
    chamfer_edges(&plate, &top, 2.0)
}
