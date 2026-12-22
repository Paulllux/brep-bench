use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let b = box_from_origin(30.0, 20.0, 12.0)?;
    let along_x: Vec<_> = all_edges(&b)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| p.y().abs() < 1e-6 && (p.z() - 12.0).abs() < 1e-6)
        })
        .collect();
    let rounded = fillet_edges(&b, &along_x, 4.0)?;
    let rim: Vec<_> = all_edges(&rounded)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                (p.x() - 30.0).abs() < 1e-6
                    && ((p.z() - 12.0).abs() < 1e-6
                        || p.y().abs() < 1e-6
                        || (p.y() < 4.0 && p.z() > 8.0))
            })
        })
        .collect();
    chamfer_edges(&rounded, &rim, 1.5)
}
