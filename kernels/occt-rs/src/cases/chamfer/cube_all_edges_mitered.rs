use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_topo::{Edge, Shape};

const SIDE: f64 = 10.0;
const DISTANCE: f64 = 2.0;
const TOLERANCE: f64 = 1e-7;

fn edge_through(solid: &Shape, target: [f64; 3]) -> Result<Edge, Refusal> {
    for edge in all_edges(solid) {
        if let Some(m) = edge_midpoint(&edge) {
            if (m.x() - target[0]).abs() < TOLERANCE
                && (m.y() - target[1]).abs() < TOLERANCE
                && (m.z() - target[2]).abs() < TOLERANCE
            {
                return Ok(edge);
            }
        }
    }
    Err(Refusal(format!("no edge through {:?}", target)))
}

pub fn build() -> Result<Shape, Refusal> {
    let mut solid = box_from_origin(SIDE, SIDE, SIDE)?;
    let mut middles = Vec::with_capacity(12);
    for axis in 0..3 {
        for &u in &[0.0, SIDE] {
            for &v in &[0.0, SIDE] {
                let mut pt = [0.0; 3];
                let others = [u, v];
                let mut oi = 0;
                for a in 0..3 {
                    if a == axis {
                        pt[a] = SIDE / 2.0;
                    } else {
                        pt[a] = others[oi];
                        oi += 1;
                    }
                }
                middles.push(pt);
            }
        }
    }
    for point in middles {
        let e = edge_through(&solid, point)?;
        let mut chamfer = MakeChamfer::new(solid);
        chamfer.add_sym(DISTANCE, &e);
        chamfer.build();
        if !chamfer.is_done() {
            return Err(Refusal(format!(
                "MakeChamfer could not chamfer the edge through {:?}",
                point
            )));
        }
        solid = chamfer.shape()?.clone();
    }
    Ok(solid)
}
