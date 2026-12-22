use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::GeomCurve;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const HEIGHT: f64 = 5.0;
const CORNER: f64 = 3.0;
const ROUND: f64 = 1.0;
const TOLERANCE: f64 = 1e-7;

fn edge_ends(edge: &Edge) -> Result<Option<(Pnt, Pnt)>, Refusal> {
    let (Some(c), f, l) = bt::curve_transformed(edge)? else {
        return Ok(None);
    };
    Ok(Some((c.value(f)?, c.value(l)?)))
}

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-10.0, -6.0, 0.0), Pnt::new(10.0, 6.0, HEIGHT))?;

    // The vertical edges: both ends over the same (x, y).
    let mut corners = MakeFillet::new(block.clone());
    for edge in all_edges(&block) {
        if let Some((a, b)) = edge_ends(&edge)? {
            if (a.x() - b.x()).abs() < TOLERANCE && (a.y() - b.y()).abs() < TOLERANCE {
                corners.add_radius(CORNER, &edge);
            }
        }
    }
    corners.build();
    if !corners.is_done() {
        return Err("MakeFillet could not round the vertical edges".into());
    }
    let rounded = corners.shape()?.clone();

    // The top rim: every edge with both ends at z = 5; they make one tangent chain.
    let mut rim = MakeFillet::new(rounded.clone());
    for edge in all_edges(&rounded) {
        if let Some((a, b)) = edge_ends(&edge)? {
            if (a.z() - HEIGHT).abs() < TOLERANCE && (b.z() - HEIGHT).abs() < TOLERANCE {
                rim.add_radius(ROUND, &edge);
            }
        }
    }
    if rim.nb_contours() == 0 {
        return Err("no edges found on top rim".into());
    }
    rim.build();
    if !rim.is_done() {
        return Err("MakeFillet could not round the top rim".into());
    }
    Ok(rim.shape()?.clone())
}
