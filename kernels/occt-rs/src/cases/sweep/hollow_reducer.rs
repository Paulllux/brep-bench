use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const LENGTH: f64 = 40.0;
const OUTER_START: f64 = 24.0;
const OUTER_END: f64 = 12.0;
const INNER_START: f64 = 20.0;
const INNER_END: f64 = 8.0;

fn square(side: f64, y: f64) -> Result<Wire, Refusal> {
    let h = side / 2.0;
    let pts = [
        Pnt::new(-h, y, -h),
        Pnt::new(h, y, -h),
        Pnt::new(h, y, h),
        Pnt::new(-h, y, h),
    ];
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

fn frustum(start: f64, end: f64) -> Result<Shape, Refusal> {
    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.add_wire(&square(start, 0.0)?);
    loft.add_wire(&square(end, LENGTH)?);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft the squares".into());
    }
    Ok(loft.shape().clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let outer = frustum(OUTER_START, OUTER_END)?;
    let inner = frustum(INNER_START, INNER_END)?;
    cut(&outer, &inner)
}
