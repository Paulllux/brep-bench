//! A lofted hopper between two rectangles, shelled inward to wall 2, open at both ends.
use crate::shared::{Refusal, Solid, collect_face_ids, shell_open, solid_from_planar_faces};

pub fn build() -> Result<Solid, Refusal> {
    let points: [[f64; 3]; 8] = [
        [-20.0, -20.0, 0.0],
        [20.0, -20.0, 0.0],
        [20.0, 20.0, 0.0],
        [-20.0, 20.0, 0.0],
        [-15.0, -5.0, 30.0],
        [15.0, -5.0, 30.0],
        [15.0, 5.0, 30.0],
        [-15.0, 5.0, 30.0],
    ];
    let faces: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let hopper = solid_from_planar_faces(&points, &faces)?;
    let open = collect_face_ids(&hopper, |face| {
        face.vertex_iter()
            .all(|vertex| vertex.point().z.abs() < 1.0e-6)
            || face
                .vertex_iter()
                .all(|vertex| (vertex.point().z - 30.0).abs() < 1.0e-6)
    })?;
    shell_open(&hopper, &open, 2.0)
}
