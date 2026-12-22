use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let profile = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(40.0, 0.0, 0.0),
        Pnt::new(40.0, 0.0, 10.0),
        Pnt::new(15.0, 0.0, 10.0),
        Pnt::new(15.0, 0.0, 30.0),
        Pnt::new(0.0, 0.0, 30.0),
    ])?;
    let block = extrude(profile.as_shape(), Vec3::new(0.0, 20.0, 0.0))?;
    let riser = nearest_face(&block, Pnt::new(15.0, 10.0, 20.0))?;
    move_faces(&block, &[(riser, 10.0)])
}
