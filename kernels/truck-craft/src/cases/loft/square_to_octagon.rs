//! A ruled square-to-octagon transition between z = 0 and z = 30.
use crate::shared::{Refusal, Solid, solid_from_planar_faces};

pub fn build() -> Result<Solid, Refusal> {
    let points: [[f64; 3]; 12] = [
        [-20.0, -20.0, 0.0],
        [20.0, -20.0, 0.0],
        [20.0, 20.0, 0.0],
        [-20.0, 20.0, 0.0],
        [6.0, -14.0, 30.0],
        [14.0, -6.0, 30.0],
        [14.0, 6.0, 30.0],
        [6.0, 14.0, 30.0],
        [-6.0, 14.0, 30.0],
        [-14.0, 6.0, 30.0],
        [-14.0, -6.0, 30.0],
        [-6.0, -14.0, 30.0],
    ];
    let faces: [&[usize]; 10] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7, 8, 9, 10, 11],
        &[0, 1, 4, 11],
        &[1, 2, 6, 5],
        &[2, 3, 8, 7],
        &[3, 0, 10, 9],
        &[1, 5, 4],
        &[2, 7, 6],
        &[3, 9, 8],
        &[0, 11, 10],
    ];
    solid_from_planar_faces(&points, &faces)
}
