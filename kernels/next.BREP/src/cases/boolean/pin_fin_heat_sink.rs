//! A block from the origin to (60, 40, 14) milled down to a base 4 thick with 150 square pins, 2 by 2, on it:
//! 16 channels along y cut one after another, then 11 along x, all to the plane z = 4.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut sink = make_box_brep(p(0.0, 0.0, 0.0), 60.0, 40.0, 14.0)?;
    // the channels between the pins are 2 wide; those at the edges run 1 past the block
    for i in 0..16 {
        sink = cut(&sink, &make_box_brep(p(4.0 * i as f64 - 1.0, -1.0, 4.0), 2.0, 42.0, 11.0)?)?;
    }
    for j in 0..11 {
        sink = cut(&sink, &make_box_brep(p(-1.0, 4.0 * j as f64 - 1.0, 4.0), 62.0, 2.0, 11.0)?)?;
    }
    Ok(sink)
}
