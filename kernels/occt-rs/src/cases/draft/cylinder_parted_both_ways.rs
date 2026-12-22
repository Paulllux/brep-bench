use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 10.0;
const HEIGHT: f64 = 20.0;
const PARTING: f64 = 10.0;
const DRAFT: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let lower = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), RADIUS, PARTING)?;
    let upper = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, PARTING), Dir::DZ),
        RADIUS,
        HEIGHT - PARTING,
    )?;
    let cyl = fuse(&lower, &upper)?;
    let neutral = Pnt::new(0.0, 0.0, PARTING);
    let up_face = face_through(&cyl, Pnt::new(RADIUS, 0.0, 0.5 * (PARTING + HEIGHT)))?;
    let up = draft_faces(&cyl, &[up_face], DRAFT, neutral, Dir::DZ)?;
    let lo_face = face_through(&up, Pnt::new(RADIUS, 0.0, 0.5 * PARTING))?;
    draft_faces(&up, &[lo_face], DRAFT, neutral, Dir::DZ.reversed())
}
