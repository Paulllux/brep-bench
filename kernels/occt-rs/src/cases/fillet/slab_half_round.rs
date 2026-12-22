use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const LENGTH: f64 = 10.0;
const WIDTH: f64 = 4.0;
const HEIGHT: f64 = 6.0;
const RADIUS: f64 = 2.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_from_origin(LENGTH, WIDTH, HEIGHT)?;
    let mut fillet = MakeFillet::new(block.clone());
    // The top face's two edges along x: both ends at z = 6, and at the same y.
    for edge in all_edges(&block) {
        let (v1, v2) = top_exp::vertices(&edge, false);
        if v1.is_null() || v2.is_null() {
            continue;
        }
        let a = bt::pnt(&v1);
        let b = bt::pnt(&v2);
        if (a.z() - HEIGHT).abs() < TOLERANCE
            && (b.z() - HEIGHT).abs() < TOLERANCE
            && (a.y() - b.y()).abs() < TOLERANCE
        {
            fillet.add_radius(RADIUS, &edge);
        }
    }
    if fillet.nb_contours() != 2 {
        return Err(Refusal(format!(
            "{} top edges along x",
            fillet.nb_contours()
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the top's two long edges".into());
    }
    Ok(fillet.shape()?.clone())
}
