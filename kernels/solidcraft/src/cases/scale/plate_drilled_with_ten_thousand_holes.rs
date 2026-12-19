//! The plate (0, 0, 0)–(400, 400, 2) drilled with a 100 × 100 grid of through holes of radius 1.5
//! at (2 + 4i, 2 + 4j): each hole its cylinder cut from the plate, one after another. The cuts
//! are the kernel's own booleans, without the checks ops makes of every operand and result
//! ([`cut_all_in_kernel`]). (The 50 × 50 quarter of it cut through solidcraft-kernel one hole at
//! a time took 25 minutes; its cylinders united first and cut in one, past 40.)
use crate::shared::boolean::cut_all_in_kernel;
use crate::Refusal;
use solidcore_ops::{make_box, make_cylinder, Body};

pub fn build() -> Result<Body, Refusal> {
    let plate = make_box([0.0, 0.0, 0.0], [400.0, 400.0, 2.0])?;
    let mut drills = Vec::with_capacity(10000);
    for i in 0..100 {
        for j in 0..100 {
            drills.push(make_cylinder([2.0 + 4.0 * i as f64, 2.0 + 4.0 * j as f64, -1.0], 1.5, 4.0)?);
        }
    }
    cut_all_in_kernel(plate, drills)
}
