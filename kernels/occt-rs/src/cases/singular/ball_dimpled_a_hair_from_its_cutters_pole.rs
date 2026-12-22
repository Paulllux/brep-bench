use crate::helpers::{cut, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 10.0;
const DIMPLE_RADIUS: f64 = 0.8;
const DIMPLE_DISTANCE: f64 = 10.4;
const DIMPLE_HEIGHT: f64 = 5.501;

pub fn build() -> Result<Shape, Refusal> {
    let bearing = 120.0_f64.to_radians();
    let rho = (DIMPLE_DISTANCE * DIMPLE_DISTANCE - DIMPLE_HEIGHT * DIMPLE_HEIGHT).sqrt();
    let centre = Pnt::new(rho * bearing.cos(), rho * bearing.sin(), DIMPLE_HEIGHT);
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let dimple = sphere(centre, DIMPLE_RADIUS)?;
    cut(&ball, &dimple)
}
