use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-10.0, -10.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    let bore = cyl_z((0.0, 0.0, 4.0), 4.0, 7.0)?;
    let solid = cut(&block, &bore)?;
    let edges = edges_where(&solid, on_circle((0.0, 0.0, 4.0), 4.0));
    let solid = fillet_edges(&solid, &edges, 1.0)?;
    let face = nearest_face(&solid, Pnt::new(0.0, -3.7071067811865475, 4.292893218813452))?;
    defeature(&solid, &[face])
}
