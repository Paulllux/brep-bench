//! The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15°
//! in as they rise; all twelve of its edges rounded to 4 in one fillet, each selected by its middle:
//! no ball of radius 4 touches the top, so the top is rounded away.
//!
//! The block is the kernel's box with its four sides drafted for the pull +z about the floor.
use crate::solids::draft::walls;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{draft_faces, fillet_edges, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-12.0, -8.0, 0.0), 24.0, 16.0, 20.0)?;
    let sides = walls(&block, |_| true)?;
    let block = draft_faces(&block, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, 0.0), 15.0f64.to_radians())?;
    let k = 20.0 * 15.0f64.to_radians().tan();
    let (a, b, m) = (12.0 - k, 8.0 - k, 6.0 - k / 2.0);
    let middles = [
        // the floor's four, the top's four
        p(0.0, -8.0, 0.0), p(12.0, 0.0, 0.0), p(0.0, 8.0, 0.0), p(-12.0, 0.0, 0.0),
        p(0.0, -b, 20.0), p(a, 0.0, 20.0), p(0.0, b, 20.0), p(-a, 0.0, 20.0),
        // the four leaning corners, halfway up
        p(m + 6.0, m + 2.0, 10.0), p(-m - 6.0, m + 2.0, 10.0),
        p(-m - 6.0, -m - 2.0, 10.0), p(m + 6.0, -m - 2.0, 10.0),
    ];
    Ok(fillet_edges(&block, &middles, None, 4.0, false, None)?)
}
