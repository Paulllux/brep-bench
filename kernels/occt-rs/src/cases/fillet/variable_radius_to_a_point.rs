use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const SIDE: f64 = 10.0;
const RADIUS_BOTTOM: f64 = 2.0;
const RADIUS_TOP: f64 = 0.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let mut matched: Vec<_> = all_edges(&cube)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.x() - SIDE).abs() < TOLERANCE && (p.y() - SIDE).abs() < TOLERANCE)
        })
        .collect();
    if matched.len() != 1 {
        return Err(Refusal(format!("{} matching edges found", matched.len())));
    }
    let edge = matched.remove(0);
    let (v1, _) = top_exp::vertices(&edge, false);
    let first = bt::pnt(&v1);
    let mut fillet = MakeFillet::new(cube);
    if first.z() < SIDE / 2.0 {
        fillet.add_variable(RADIUS_BOTTOM, RADIUS_TOP, &edge);
    } else {
        fillet.add_variable(RADIUS_TOP, RADIUS_BOTTOM, &edge);
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the edge with a radius shrinking to nought".into());
    }
    Ok(fillet.shape()?.clone())
}
