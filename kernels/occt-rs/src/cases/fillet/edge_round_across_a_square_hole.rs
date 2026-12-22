use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 20.0))?;
    let hole = box_corners(Pnt::new(16.0, 2.0, -1.0), Pnt::new(24.0, 10.0, 21.0))?;
    let holed = cut(&block, &hole)?;
    let target = Pnt::new(20.0, 0.0, 20.0);
    let front: Vec<_> = all_edges(&holed)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| m.distance(&target) < TOLERANCE))
        .collect();
    fillet_edges(&holed, &front, 6.0)
}
