use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_gp::{Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const SIDE: f64 = 6.0;
const HEIGHT: f64 = 10.0;
const RADIUS_BOTTOM: f64 = 1.0;
const RADIUS_TOP: f64 = 4.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = (0..6)
        .map(|k| {
            let a = ((60 * k) as f64).to_radians();
            Pnt::new(SIDE * a.cos(), SIDE * a.sin(), 0.0)
        })
        .collect();
    let face = polygon_face(&pts)?;
    let prism = extrude(face.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let mut matched: Vec<_> = all_edges(&prism)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.x() - SIDE).abs() < TOLERANCE && p.y().abs() < TOLERANCE)
        })
        .collect();
    if matched.len() != 1 {
        return Err(Refusal(format!("{} obtuse edges found", matched.len())));
    }
    let edge = matched.remove(0);
    let (v1, _) = top_exp::vertices(&edge, false);
    let first = bt::pnt(&v1);
    let mut fillet = MakeFillet::new(prism);
    if first.z() < HEIGHT / 2.0 {
        fillet.add_variable(RADIUS_BOTTOM, RADIUS_TOP, &edge);
    } else {
        fillet.add_variable(RADIUS_TOP, RADIUS_BOTTOM, &edge);
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the obtuse edge with a growing radius".into());
    }
    Ok(fillet.shape()?.clone())
}
