use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const HEIGHT: f64 = 5.0;
const ROUND: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts = [
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(9.0, 0.0, 0.0),
        Pnt::new(9.0, 3.0, 0.0),
        Pnt::new(3.0, 3.0, 0.0),
        Pnt::new(3.0, 7.0, 0.0),
        Pnt::new(0.0, 7.0, 0.0),
    ];
    let face = polygon_face(&pts)?;
    let prism = extrude(face.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let convex: Vec<_> = all_edges(&prism)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| !((p.x() - 3.0).abs() < 1e-9 && (p.y() - 3.0).abs() < 1e-9))
        })
        .collect();
    if convex.len() != 17 {
        return Err(Refusal(format!("{} convex edges", convex.len())));
    }
    fillet_edges(&prism, &convex, ROUND)
}
