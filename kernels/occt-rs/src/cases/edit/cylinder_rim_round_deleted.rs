use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::SQRT_2;

pub fn build() -> Result<Shape, Refusal> {
    let solid = cyl_z((0.0, 0.0, 0.0), 6.0, 10.0)?;
    let edges = edges_where(&solid, on_circle((0.0, 0.0, 10.0), 6.0));
    let solid = fillet_edges(&solid, &edges, 2.0)?;
    let round = nearest_face(&solid, Pnt::new(0.0, -(4.0 + SQRT_2), 8.0 + SQRT_2))?;
    defeature(&solid, &[round])
}
