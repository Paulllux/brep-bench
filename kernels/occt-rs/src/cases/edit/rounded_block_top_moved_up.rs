use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

fn round_top_back(block: &Shape, top_z: f64) -> Result<Shape, Refusal> {
    let edges = edges_where(block, |m| {
        (m.y() - 30.0).abs() < 1e-5 && (m.z() - top_z).abs() < 1e-5
    });
    fillet_edges(block, &edges, 3.0)
}

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 10.0))?;
    let block = round_top_back(&block, 10.0)?;
    let k = 3.0 * (1.0 - 0.5_f64.sqrt());
    let round_face = nearest_face(&block, Pnt::new(20.0, 30.0 - k, 10.0 - k))?;
    let sharp = defeature(&block, &[round_face])?;
    let top = nearest_face(&sharp, Pnt::new(20.0, 15.0, 10.0))?;
    let raised = move_faces(&sharp, &[(top, 6.0)])?;
    round_top_back(&raised, 16.0)
}
