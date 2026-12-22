use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;

const ON_PLATE: f64 = 1.0;
const ANGLE_DEG: f64 = 50.0;

fn filled_by_revolved(solid: &Shape, section: &[(f64, f64)]) -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = section.iter().map(|&(rho, z)| Pnt::new(rho, 0.0, z)).collect();
    let face = polygon_face(&pts)?;
    let fill = revolve(face.as_shape(), gp::OZ, 2.0 * PI)?;
    fuse(solid, &fill)
}

pub fn build() -> Result<Shape, Refusal> {
    let angle = ANGLE_DEG.to_radians();
    let plate = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -6.0), gp::DZ), 8.0, 6.0)?;
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?;
    let joined = fuse(&plate, &ball)?;

    let start = 5.0 + ON_PLATE;
    let sc = start * angle.cos();
    let along = sc - (sc * sc - (start * start - 25.0)).sqrt();
    let end = (start - along * angle.cos(), along * angle.sin());
    filled_by_revolved(&joined, &[(5.0, 0.0), (start, 0.0), end])
}
