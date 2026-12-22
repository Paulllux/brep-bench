use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const LENGTH: f64 = 20.0;
const WIDTH: f64 = 12.0;
const HEIGHT: f64 = 10.0;
const DRAFT_DEG: f64 = 5.0;

fn rect_wire(x0: f64, y0: f64, x1: f64, y1: f64, z: f64) -> Result<Wire, Refusal> {
    polygon_wire(&[
        Pnt::new(x0, y0, z),
        Pnt::new(x1, y0, z),
        Pnt::new(x1, y1, z),
        Pnt::new(x0, y1, z),
    ])
}

pub fn build() -> Result<Shape, Refusal> {
    let d = HEIGHT * DRAFT_DEG.to_radians().tan();
    let w_bot = rect_wire(0.0, 0.0, LENGTH, WIDTH, 0.0)?;
    let w_top = rect_wire(-d, -d, LENGTH + d, WIDTH + d, HEIGHT)?;

    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the outward drafted box".into());
    }
    Ok(loft.shape().clone())
}
