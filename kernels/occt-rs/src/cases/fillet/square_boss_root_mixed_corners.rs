use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

fn is_upright(p: Pnt) -> bool {
    p.z() > 5.0
        && p.z() < 15.0
        && (p.x() - 12.0).abs().min((p.x() - 28.0).abs()) < 1e-9
        && (p.y() - 7.0).abs().min((p.y() - 23.0).abs()) < 1e-9
}

fn is_root(p: Pnt) -> bool {
    (p.z() - 5.0).abs() < 1e-9
        && p.x() > 12.0 - 1e-9
        && p.x() < 28.0 + 1e-9
        && p.y() > 7.0 - 1e-9
        && p.y() < 23.0 + 1e-9
}

pub fn build() -> Result<Shape, Refusal> {
    let base = box_from_origin(40.0, 30.0, 5.0)?;
    let boss = box_corners(Pnt::new(12.0, 7.0, 5.0), Pnt::new(28.0, 23.0, 15.0))?;
    let plate = fuse(&base, &boss)?;
    let uprights: Vec<_> = all_edges(&plate)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(is_upright))
        .collect();
    let plate = fillet_edges(&plate, &uprights, 3.0)?;
    let root: Vec<_> = all_edges(&plate)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(is_root))
        .collect();
    fillet_edges(&plate, &root, 2.0)
}
