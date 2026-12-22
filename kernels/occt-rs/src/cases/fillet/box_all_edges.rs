use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

const SIDE: f64 = 10.0;
const RADIUS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let edges = all_edges(&cube);
    fillet_edges(&cube, &edges, RADIUS)
}
