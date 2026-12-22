use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const BREAK: f64 = 0.0001;
const HEIGHT: f64 = 5.0;
const RADIUS: f64 = 1.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let pts = [
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(10.0, 0.0, 0.0),
        Pnt::new(10.0, 10.0 - BREAK, 0.0),
        Pnt::new(10.0 - BREAK, 10.0, 0.0),
        Pnt::new(0.0, 10.0, 0.0),
    ];
    let section = polygon_face(&pts)?;
    let block = extrude(section.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let targets = [(10.0, 10.0 - BREAK), (10.0 - BREAK, 10.0)];
    let ends: Vec<_> = all_edges(&block)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                targets
                    .iter()
                    .any(|&(x, y)| (p.x() - x).abs() < TOLERANCE && (p.y() - y).abs() < TOLERANCE)
            })
        })
        .collect();
    fillet_edges(&block, &ends, RADIUS)
}
