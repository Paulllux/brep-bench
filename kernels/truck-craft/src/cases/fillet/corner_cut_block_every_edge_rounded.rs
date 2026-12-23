//! A block with an aslant corner cut, all fifteen edges rounded to radius 3/2.
use crate::shared::{Refusal, Solid, fillet_selected, solid_from_planar_faces};

pub fn build() -> Result<Solid, Refusal> {
    let points: [[f64; 3]; 10] = [
        [6.0, 0.0, 0.0],
        [0.0, 4.0, 0.0],
        [0.0, 0.0, 2.0],
        [20.0, 0.0, 0.0],
        [20.0, 14.0, 0.0],
        [0.0, 14.0, 0.0],
        [0.0, 14.0, 10.0],
        [0.0, 0.0, 10.0],
        [20.0, 0.0, 10.0],
        [20.0, 14.0, 10.0],
    ];
    let faces: [&[usize]; 7] = [
        &[0, 1, 5, 4, 3],
        &[3, 4, 9, 8],
        &[5, 6, 9, 4],
        &[7, 8, 9, 6],
        &[1, 2, 7, 6, 5],
        &[0, 3, 8, 7, 2],
        &[0, 2, 1],
    ];
    let block = solid_from_planar_faces(&points, &faces)?;
    fillet_selected(&block, 1.5, |_, _| true)
}
