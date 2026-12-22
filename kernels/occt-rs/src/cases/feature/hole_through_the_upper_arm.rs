use crate::helpers::{cut, cylinder, extrude, polygon_face};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, Vec3};
use occt_topo::Shape;

const SECTION: [(f64, f64); 8] = [
    (0.0, 0.0),
    (40.0, 0.0),
    (40.0, 6.0),
    (6.0, 6.0),
    (6.0, 24.0),
    (40.0, 24.0),
    (40.0, 30.0),
    (0.0, 30.0),
];
const RADIUS: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = SECTION
        .iter()
        .map(|&(x, z)| Pnt::new(x, -10.0, z))
        .collect();
    let face = polygon_face(&pts)?;
    let bracket = extrude(face.as_shape(), Vec3::new(0.0, 20.0, 0.0))?;
    // Drill from z = 15 (in the gap between arms) through z = 31 (above upper arm).
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(28.0, 0.0, 15.0), gp::DZ),
        RADIUS,
        16.0,
    )?;
    cut(&bracket, &drill)
}
