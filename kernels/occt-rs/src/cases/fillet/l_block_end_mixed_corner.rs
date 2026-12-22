use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

fn on_end_chain(p: Pnt) -> bool {
    p.y().abs() < 1e-9
        && (((p.x() - 6.0).abs() < 1e-9 && p.z() > 8.0 - 1e-9)
            || ((p.z() - 6.0).abs() < 1e-9 && p.x() > 8.0 - 1e-9)
            || (((p.x() - 8.0).powi(2) + (p.z() - 8.0).powi(2) - 4.0).abs() < 1e-6
                && p.x() < 8.0
                && p.z() < 8.0))
}

pub fn build() -> Result<Shape, Refusal> {
    let foot = box_from_origin(20.0, 10.0, 6.0)?;
    let upright = box_from_origin(6.0, 10.0, 20.0)?;
    let block = fuse(&foot, &upright)?;
    let concave: Vec<_> = all_edges(&block)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.x() - 6.0).abs() < 1e-9 && (p.z() - 6.0).abs() < 1e-9)
        })
        .collect();
    let block = fillet_edges(&block, &concave, 2.0)?;
    let chain: Vec<_> = all_edges(&block)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(on_end_chain))
        .collect();
    fillet_edges(&block, &chain, 2.0)
}
