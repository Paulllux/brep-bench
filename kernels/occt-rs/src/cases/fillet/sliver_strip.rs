use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const LENGTH: f64 = 20.0;
const WIDTH: f64 = 10.0;
const THICKNESS: f64 = 2.0;
const RADIUS: f64 = 0.9999;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_from_origin(LENGTH, WIDTH, THICKNESS)?;
    let mut fillet = MakeFillet::new(plate.clone());
    // The face y = 10's two edges along x: both ends at y = 10, and at the same z.
    for edge in all_edges(&plate) {
        let (v1, v2) = top_exp::vertices(&edge, false);
        if v1.is_null() || v2.is_null() {
            continue;
        }
        let a = bt::pnt(&v1);
        let b = bt::pnt(&v2);
        if (a.y() - WIDTH).abs() < TOLERANCE
            && (b.y() - WIDTH).abs() < TOLERANCE
            && (a.z() - b.z()).abs() < TOLERANCE
        {
            fillet.add_radius(RADIUS, &edge);
        }
    }
    if fillet.nb_contours() != 2 {
        return Err(Refusal(format!(
            "{} edges of y = {} along x",
            fillet.nb_contours(),
            WIDTH
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the two edges".into());
    }
    Ok(fillet.shape()?.clone())
}
