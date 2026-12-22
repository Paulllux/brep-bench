use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const SIDE: f64 = 10.0;
const D2: f64 = 2.0;

fn d1(z: f64) -> f64 {
    1.0 + z / 5.0
}

fn corner(z: f64) -> Result<Wire, Refusal> {
    let a = (SIDE, SIDE - d1(z));
    let b = (SIDE - D2, SIDE);
    let a_out = (a.0 + (a.0 - b.0) / 2.0, a.1 + (a.1 - b.1) / 2.0);
    let b_out = (b.0 + (b.0 - a.0) / 2.0, b.1 + (b.1 - a.1) / 2.0);
    let far = (SIDE + 3.0, SIDE + 3.0);
    polygon_wire(&[
        Pnt::new(a_out.0, a_out.1, z),
        Pnt::new(far.0, far.1, z),
        Pnt::new(b_out.0, b_out.1, z),
    ])
}

pub fn build() -> Result<Shape, Refusal> {
    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.add_wire(&corner(-1.0)?);
    loft.add_wire(&corner(SIDE + 1.0)?);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft the corner".into());
    }
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    cut(&cube, loft.shape())
}
