//! A plate from (0, 0, 0) to (400, 400, 2) drilled by a 100 × 100 grid of through holes of
//! radius 1.5 at (2 + 4i, 2 + 4j): each hole a circle extruded from z = −1 to 3, all of them
//! subtracted in one boolean.
use crate::bench::{block, boolean, cylinder, p3, V3};
use crate::Refusal;
use cadrs_kernel::{BodyId, BoolOp, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let plate = block(k, p3(0.0, 0.0, 0.0), p3(400.0, 400.0, 2.0))?;
    let mut drills = Vec::new();
    for i in 0..100 {
        for j in 0..100 {
            let c = p3(2.0 + 4.0 * i as f64, 2.0 + 4.0 * j as f64, -1.0);
            drills.push(cylinder(k, c, V3::z(), 1.5, 4.0)?);
        }
    }
    boolean(k, BoolOp::Subtract, plate, &drills)
}
