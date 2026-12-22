use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let rib = box_from_origin(4.0, 8.0, 5.0)?;
    let ends: Vec<_> = all_edges(&rib)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.y() - 8.0).abs() < 1e-9 && (p.z() - 2.5).abs() < 1e-9)
        })
        .collect();
    if ends.len() != 2 {
        return Err(Refusal(format!("{} upright edges at the end", ends.len())));
    }
    fillet_edges(&rib, &ends, 2.0 - 5e-8)
}
