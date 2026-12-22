use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let b = fuse(
        &frustum_z((0.0, 0.0, 0.0), 3.0, 5.0, 4.0)?,
        &frustum_z((0.0, 0.0, 4.0), 5.0, 2.0, 4.0)?,
    )?;
    let edges = edges_where(&b, on_circle((0.0, 0.0, 4.0), 5.0));
    let r = fillet_edges(&b, &edges, 1.0)?;
    let round = nearest_face(&r, Pnt::new(0.0, -4.825138920703175, 3.984232786315833))?;
    defeature(&r, &[round])
}
