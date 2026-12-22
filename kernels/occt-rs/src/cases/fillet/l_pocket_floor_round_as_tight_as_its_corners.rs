use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::GeomCurve;
use occt_gp::{Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const FLOOR: f64 = 3.0;
const CORNER: f64 = 1.0;
const INSIDE_CORNER: f64 = 3.0;
const ROUND: f64 = 1.0;
const TOLERANCE: f64 = 1e-7;

fn edge_ends(edge: &Edge) -> Result<Option<(Pnt, Pnt)>, Refusal> {
    let (Some(c), f, l) = bt::curve_transformed(edge)? else {
        return Ok(None);
    };
    Ok(Some((c.value(f)?, c.value(l)?)))
}

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-20.0, -20.0, 0.0), Pnt::new(20.0, 20.0, 8.0))?;
    let ell = [
        Pnt::new(-12.0, -12.0, FLOOR),
        Pnt::new(12.0, -12.0, FLOOR),
        Pnt::new(12.0, 0.0, FLOOR),
        Pnt::new(0.0, 0.0, FLOOR),
        Pnt::new(0.0, 12.0, FLOOR),
        Pnt::new(-12.0, 12.0, FLOOR),
    ];
    let section = polygon_face(&ell)?;
    let cutter = extrude(section.as_shape(), Vec3::new(0.0, 0.0, 9.0 - FLOOR))?;

    let mut corners = MakeFillet::new(cutter.clone());
    for edge in all_edges(&cutter) {
        if let Some((a, b)) = edge_ends(&edge)? {
            if (a.x() - b.x()).abs() < TOLERANCE && (a.y() - b.y()).abs() < TOLERANCE {
                let inside = a.x().abs() < TOLERANCE && a.y().abs() < TOLERANCE;
                corners.add_radius(if inside { INSIDE_CORNER } else { CORNER }, &edge);
            }
        }
    }
    corners.build();
    if !corners.is_done() {
        return Err("MakeFillet could not round the pocket's corners".into());
    }
    let pocketed = cut(&block, corners.shape()?)?;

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
