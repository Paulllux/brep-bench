use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const SIDE: f64 = 10.0;
const RADIUS: f64 = 2.0;
const TOLERANCE: f64 = 1e-7;

fn on_both_faces(p: Pnt) -> bool {
    (p.x() - SIDE).abs() < TOLERANCE && (p.y() - SIDE).abs() < TOLERANCE
}

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let mut fillet = MakeFillet::new(cube.clone());
    // The edge where the faces x = 10 and y = 10 meet is the one whose two ends lie on both.
    for edge in all_edges(&cube) {
        let (v1, v2) = top_exp::vertices(&edge, false);
        if v1.is_null() || v2.is_null() {
            continue;
        }
        if on_both_faces(bt::pnt(&v1)) && on_both_faces(bt::pnt(&v2)) {
            fillet.add_radius(RADIUS, &edge);
        }
    }
    if fillet.nb_contours() != 1 {
        return Err(Refusal(format!(
            "{} edges at x = y = {}",
            fillet.nb_contours(),
            SIDE
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the edge".into());
    }
    Ok(fillet.shape()?.clone())
}
