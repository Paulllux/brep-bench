use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;
use std::f64::consts::SQRT_2;

pub fn build() -> Result<Shape, Refusal> {
    let profile = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 0.0),
        Pnt::new(20.0, 5.0, 0.0),
        Pnt::new(5.0, 5.0, 0.0),
        Pnt::new(5.0, 15.0, 0.0),
        Pnt::new(0.0, 15.0, 0.0),
    ])?;
    let block = extrude(profile.as_shape(), Vec3::new(0.0, 0.0, 8.0))?;
    let edges = edges_where(&block, middle_at((5.0, 5.0, 4.0)));
    let block = fillet_edges(&block, &edges, 2.0)?;
    let round = nearest_face(&block, Pnt::new(7.0 - SQRT_2, 7.0 - SQRT_2, 4.0))?;
    defeature(&block, &[round])
}
