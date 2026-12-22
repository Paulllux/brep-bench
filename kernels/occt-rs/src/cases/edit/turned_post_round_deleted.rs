use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let b = fuse(
        &cyl_z((0.0, 0.0, 0.0), 5.0, 6.0)?,
        &frustum_z((0.0, 0.0, 6.0), 5.0, 2.0, 4.0)?,
    )?;
    let edges = edges_where(&b, on_circle((0.0, 0.0, 6.0), 5.0));
    let r = fillet_edges(&b, &edges, 1.0)?;
    let round = nearest_face(&r, Pnt::new(0.0, -4.948683298050514, 5.982894432683505))?;
    defeature(&r, &[round])
}
