//! A base from (-20, -12, 0) to (20, 12, 8) with two ears 6 thick standing on it, their tops half disks of radius
//! 12 about the line y = 0, z = 30, and a hole of radius 5 through both along that line.
use crate::bench::{block, cut, cylinder, p3, union, V3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let mut part = block(k, p3(-20.0, -12.0, 0.0), p3(20.0, 12.0, 8.0))?;
    for x in [-12.0, 6.0] {
        let plate = block(k, p3(x, -12.0, 8.0), p3(x + 6.0, 12.0, 30.0))?;
        let round = cylinder(k, p3(x, 0.0, 30.0), V3::x(), 12.0, 6.0)?;
        let ear = union(k, plate, round)?;
        part = union(k, part, ear)?;
    }
    let pin = cylinder(k, p3(-13.0, 0.0, 30.0), V3::x(), 5.0, 26.0)?;
    cut(k, part, pin)
}
