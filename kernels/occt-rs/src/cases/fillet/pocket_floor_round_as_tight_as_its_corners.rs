use crate::helpers::*;
use crate::Refusal;
use occt_geom::GeomCurve;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const FLOOR: f64 = 6.0;
const CORNER: f64 = 4.0;
const ROUND: f64 = 4.0;
const TOLERANCE: f64 = 1e-7;

fn edge_ends(edge: &Edge) -> Result<Option<(Pnt, Pnt)>, Refusal> {
    let (Some(c), f, l) = bt::curve_transformed(edge)? else {
        return Ok(None);
    };
    Ok(Some((c.value(f)?, c.value(l)?)))
}

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-40.0, -30.0, 0.0), Pnt::new(40.0, 30.0, 16.0))?;
    let cutter = box_corners(Pnt::new(-25.0, -15.0, FLOOR), Pnt::new(25.0, 15.0, 17.0))?;
    let mut upright = Vec::new();
    for edge in all_edges(&cutter) {
        if let Some((a, b)) = edge_ends(&edge)? {
            if (a.x() - b.x()).abs() < TOLERANCE && (a.y() - b.y()).abs() < TOLERANCE {
                upright.push(edge);
            }
        }
    }
    let rounded_cutter = fillet_edges(&cutter, &upright, CORNER)?;
    let pocketed = cut(&block, &rounded_cutter)?;
    let mut floor_edges = Vec::new();
    for edge in all_edges(&pocketed) {
        if let Some((a, b)) = edge_ends(&edge)? {
            if (a.z() - FLOOR).abs() < TOLERANCE && (b.z() - FLOOR).abs() < TOLERANCE {
                floor_edges.push(edge);
            }
        }
    }
    if floor_edges.is_empty() {
        return Err("no edges on pocket floor".into());
    }
    fillet_edges(&pocketed, &floor_edges, ROUND)
}
