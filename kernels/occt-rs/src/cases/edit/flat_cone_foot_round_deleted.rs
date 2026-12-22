use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = frustum_z((0.0, 0.0, 0.0), 6.5, 0.0, 3.5)?;
    let edges = edges_where(&solid, on_circle((0.0, 0.0, 0.0), 6.5));
    let solid = fillet_edges(&solid, &edges, 0.15)?;
    let round = nearest_face(&solid, Pnt::new(6.0504881217758575, 0.0, 0.11332984693411374))?;
    defeature(&solid, &[round])
}
