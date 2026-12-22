use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::Shape;

const HEIGHT: f64 = 12.0;
const DRAFT_DEG: f64 = 6.0;

pub fn build() -> Result<Shape, Refusal> {
    let d = HEIGHT * DRAFT_DEG.to_radians().tan();
    let w_bot = polygon_wire(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(30.0, 0.0, 0.0),
        Pnt::new(30.0, 10.0, 0.0),
        Pnt::new(10.0, 10.0, 0.0),
        Pnt::new(10.0, 25.0, 0.0),
        Pnt::new(0.0, 25.0, 0.0),
    ])?;
    let w_top = polygon_wire(&[
        Pnt::new(d, d, HEIGHT),
        Pnt::new(30.0 - d, d, HEIGHT),
        Pnt::new(30.0 - d, 10.0 - d, HEIGHT),
        Pnt::new(10.0 - d, 10.0 - d, HEIGHT),
        Pnt::new(10.0 - d, 25.0 - d, HEIGHT),
        Pnt::new(d, 25.0 - d, HEIGHT),
    ])?;

    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the drafted L-block".into());
    }
    Ok(loft.shape().clone())
}
