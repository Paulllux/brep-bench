//! A block from the origin to (60, 40, 14) milled down to a base 4 thick with 150 square pins, 2 by 2, on it:
//! 16 channels along y cut one after another, then 11 along x, all to the plane z = 4.
use crate::bench::{block, cut, p3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let mut sink = block(k, p3(0.0, 0.0, 0.0), p3(60.0, 40.0, 14.0))?;
    // the channels between the pins are 2 wide; those at the edges run 1 past the block
    for i in 0..16 {
        let x = 4.0 * i as f64;
        let channel = block(k, p3(x - 1.0, -1.0, 4.0), p3(x + 1.0, 41.0, 15.0))?;
        sink = cut(k, sink, channel)?;
    }
    for j in 0..11 {
        let y = 4.0 * j as f64;
        let channel = block(k, p3(-1.0, y - 1.0, 4.0), p3(61.0, y + 1.0, 15.0))?;
        sink = cut(k, sink, channel)?;
    }
    Ok(sink)
}
