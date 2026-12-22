use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

const LENGTH: f64 = 40.0;
const WIDTH: f64 = 30.0;
const THICKNESS: f64 = 6.0;
const RADIUS: f64 = THICKNESS / 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_from_origin(LENGTH, WIDTH, THICKNESS)?;
    let edges = all_edges(&plate);
    fillet_edges(&plate, &edges, RADIUS)
}
