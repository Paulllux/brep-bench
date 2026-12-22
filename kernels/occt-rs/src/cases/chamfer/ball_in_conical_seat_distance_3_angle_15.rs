use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;

const UP_CONE: f64 = 3.0;
const ANGLE_DEG: f64 = 15.0;

fn filled_by_revolved(solid: &Shape, section: &[(f64, f64)]) -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = section.iter().map(|&(rho, z)| Pnt::new(rho, 0.0, z)).collect();
    let face = polygon_face(&pts)?;
    let fill = revolve(face.as_shape(), gp::OZ, 2.0 * PI)?;
    fuse(solid, &fill)
}

pub fn build() -> Result<Shape, Refusal> {
    let angle = ANGLE_DEG.to_radians();
    let plate = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -6.0), gp::DZ), 8.0, 11.0)?;
    let hollow = cone(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 1.0), gp::DZ), 0.0, 8.0, 4.0)?;
    let seat = cut(&plate, &hollow)?;
    let joined = fuse(&seat, &sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?)?;

    let up_cone = (2.0 / 5.0_f64.sqrt(), 1.0 / 5.0_f64.sqrt());
    let start = (4.0 + UP_CONE * up_cone.0, 3.0 + UP_CONE * up_cone.1);
    let heading = (-up_cone.1).atan2(-up_cone.0) - angle;
    let along = (heading.cos(), heading.sin());
    let toward = start.0 * along.0 + start.1 * along.1;
    let run = -toward - (toward * toward - (start.0 * start.0 + start.1 * start.1 - 25.0)).sqrt();
    let end = (start.0 + run * along.0, start.1 + run * along.1);
    let inside = (4.0 - up_cone.0, 3.0 - up_cone.1);
    filled_by_revolved(&joined, &[inside, start, end])
}
