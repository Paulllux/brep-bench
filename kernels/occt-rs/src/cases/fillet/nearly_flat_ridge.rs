use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const HEIGHT: f64 = 6.0;
const RADIUS: f64 = 180.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let peak = 5.0 + 4.0 * 0.5_f64.to_radians().tan();
    let section = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(8.0, 0.0, 0.0),
        Pnt::new(8.0, 5.0, 0.0),
        Pnt::new(4.0, peak, 0.0),
        Pnt::new(0.0, 5.0, 0.0),
    ])?;
    let prism = extrude(section.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let ridge: Vec<_> = all_edges(&prism)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.x() - 4.0).abs() < TOLERANCE && (p.y() - peak).abs() < TOLERANCE)
        })
        .collect();
    fillet_edges(&prism, &ridge, RADIUS)
}
