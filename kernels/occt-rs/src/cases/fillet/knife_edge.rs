use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const HEIGHT: f64 = 6.0;
const RADIUS: f64 = 0.1;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let tip = 10.0 * 5.0_f64.to_radians().tan();
    let section = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(10.0, 0.0, 0.0),
        Pnt::new(10.0, tip, 0.0),
    ])?;
    let wedge = extrude(section.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let blade: Vec<_> = all_edges(&wedge)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|p| p.x().abs() < TOLERANCE && p.y().abs() < TOLERANCE))
        .collect();
    fillet_edges(&wedge, &blade, RADIUS)
}
