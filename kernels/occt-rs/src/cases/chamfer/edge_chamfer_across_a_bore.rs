use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let b = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 20.0))?;
    let drill = cylinder(Ax2::from_pnt_dir(Pnt::new(20.0, 6.0, -1.0), gp::DZ), 4.0, 22.0)?;
    let bored = cut(&b, &drill)?;
    let target = Pnt::new(20.0, 0.0, 20.0);
    let front: Vec<_> = all_edges(&bored)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| m.distance(&target) < TOLERANCE))
        .collect();
    chamfer_edges(&bored, &front, 5.0)
}
