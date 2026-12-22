use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const SQUARE: [(f64, f64, f64); 4] = [
    (10.0, 0.0, -10.0),
    (-10.0, 0.0, -10.0),
    (-10.0, 0.0, 10.0),
    (10.0, 0.0, 10.0),
];
const DIAMOND: [(f64, f64, f64); 4] = [
    (0.0, 40.0, -12.0),
    (-12.0, 40.0, 0.0),
    (0.0, 40.0, 12.0),
    (12.0, 40.0, 0.0),
];

fn polygon(corners: &[(f64, f64, f64)]) -> Result<Wire, Refusal> {
    let pts: Vec<Pnt> = corners.iter().map(|&(x, y, z)| Pnt::new(x, y, z)).collect();
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&polygon(&SQUARE)?);
    loft.add_wire(&polygon(&DIAMOND)?);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft the square to the diamond".into());
    }
    Ok(loft.shape().clone())
}
