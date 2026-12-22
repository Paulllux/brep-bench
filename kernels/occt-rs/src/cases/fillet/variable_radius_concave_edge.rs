use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_gp::{Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const DEPTH: f64 = 10.0;
const RADIUS_FRONT: f64 = 1.0;
const RADIUS_BACK: f64 = 3.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let face = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 4.0),
        Pnt::new(6.0, 0.0, 4.0),
        Pnt::new(6.0, 0.0, 12.0),
        Pnt::new(0.0, 0.0, 12.0),
    ])?;
    let block = extrude(face.as_shape(), Vec3::new(0.0, DEPTH, 0.0))?;
    let mut matched: Vec<_> = all_edges(&block)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.x() - 6.0).abs() < TOLERANCE && (p.z() - 4.0).abs() < TOLERANCE)
        })
        .collect();
    if matched.len() != 1 {
        return Err(Refusal(format!("{} inside edges found", matched.len())));
    }
    let edge = matched.remove(0);
    let (v1, _) = top_exp::vertices(&edge, false);
    let first = bt::pnt(&v1);
    let mut fillet = MakeFillet::new(block);
    if first.y() < DEPTH / 2.0 {
        fillet.add_variable(RADIUS_FRONT, RADIUS_BACK, &edge);
    } else {
        fillet.add_variable(RADIUS_BACK, RADIUS_FRONT, &edge);
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the inside edge with a growing radius".into());
    }
    Ok(fillet.shape()?.clone())
}
