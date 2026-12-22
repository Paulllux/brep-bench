use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt, Vec3};
use occt_topo::Shape;

const OUTLINE: [(f64, f64); 8] = [
    (0.0, 0.0),
    (20.0, 0.0),
    (20.0, 4.0),
    (13.0, 4.0),
    (13.0, 16.0),
    (7.0, 16.0),
    (7.0, 4.0),
    (0.0, 4.0),
];
const HEIGHT: f64 = 8.0;
const DRAFT: f64 = 45.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let floor = polygon_face(&pts)?;
    let block = extrude(floor.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let mut sides = Vec::with_capacity(OUTLINE.len());
    for i in 0..OUTLINE.len() {
        let a = OUTLINE[i];
        let b = OUTLINE[(i + 1) % OUTLINE.len()];
        sides.push(face_through(
            &block,
            Pnt::new(0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1), 0.5 * HEIGHT),
        )?);
    }
    draft_faces(&block, &sides, DRAFT, Pnt::new(0.0, 0.0, 0.0), Dir::DZ)
}
