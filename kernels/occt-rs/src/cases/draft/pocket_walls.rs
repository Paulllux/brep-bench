use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const BLOCK: (f64, f64, f64) = (40.0, 30.0, 15.0);
const X0: f64 = 8.0;
const Y0: f64 = 8.0;
const Z0: f64 = 5.0;
const X1: f64 = 32.0;
const Y1: f64 = 22.0;
const Z1: f64 = 15.0;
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
    let block = box_from_origin(BLOCK.0, BLOCK.1, BLOCK.2)?;
    let z_top = Z1 + 1.0;
    let outset = (z_top - Z0) * DRAFT_DEG.to_radians().tan();
    let w_bot = rect_wire(X0, Y0, X1, Y1, Z0)?;
    let w_top = rect_wire(X0 - outset, Y0 - outset, X1 + outset, Y1 + outset, z_top)?;

    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the drafted pocket cutter".into());
    }
    cut(&block, loft.shape())
}
