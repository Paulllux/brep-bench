//! A heat sink milled from the block from the origin to (60, 40, 14): 27 channels cut down to the
//! plane z = 4 one after another, each its own cut, first the 16 along y and then the 11 along x,
//! leaving 150 pins 2 by 2 on a pitch of 4 standing on a base 4 thick.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::topo::Brep;

const FLOOR: f64 = 4.;
const TOP: f64 = 14.;

/// The spans a row of channels clears, across a side `length` long: 0 to 1, 4i + 3 to 4i + 5 for
/// each gap between two pins, and the last unit.
fn channels(length: f64) -> Vec<[f64; 2]> {
    let gaps = (length / 4.) as usize - 1;
    let mut spans = vec![[0., 1.]];
    spans.extend((0..gaps).map(|i| [4. * i as f64 + 3., 4. * i as f64 + 5.]));
    spans.push([length - 1., length]);
    spans
}

pub fn build() -> Result<Brep, String> {
    let (x, y) = (60., 40.);
    let mut part = block([0., 0., 0.], [x, y, TOP])?;
    // each channel's cutter runs past the block's sides and top, its floor on z = 4
    for [a, b] in channels(x) {
        part = combined(&part, &block([a, -1., FLOOR], [b, y + 1., TOP + 1.])?, Op::Cut, 0.)?;
    }
    for [a, b] in channels(y) {
        part = combined(&part, &block([-1., a, FLOOR], [x + 1., b, TOP + 1.])?, Op::Cut, 0.)?;
    }
    Ok(part)
}
