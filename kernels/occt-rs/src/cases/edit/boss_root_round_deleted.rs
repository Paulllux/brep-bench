use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let plate = cyl_z((0.0, 0.0, -4.0), 8.0, 4.0)?;
    let boss = cyl_z((0.0, 0.0, 0.0), 3.0, 8.0)?;
    let solid = fuse(&plate, &boss)?;
    let edges = edges_where(&solid, on_circle((0.0, 0.0, 0.0), 3.0));
    let solid = fillet_edges(&solid, &edges, 1.0)?;
    let s = 0.5_f64.sqrt();
    let round = nearest_face(&solid, Pnt::new(0.0, -(4.0 - s), 1.0 - s))?;
    defeature(&solid, &[round])
}
