use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;

fn cut_by_revolved(solid: &Shape, section: &[(f64, f64)]) -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = section.iter().map(|&(rho, z)| Pnt::new(rho, 0.0, z)).collect();
    let face = polygon_face(&pts)?;
    let tool = revolve(face.as_shape(), gp::OZ, 2.0 * PI)?;
    cut(solid, &tool)
}

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?;
    let upper = box_at(Pnt::new(-20.0, -20.0, 0.0), 40.0, 40.0, 20.0)?;
    let hemisphere = common(&ball, &upper)?;
    let slope = (3.0 * 11.0_f64.sqrt() / 10.0) / 4.9;
    cut_by_revolved(&hemisphere, &[(0.0, 0.0), (10.0, 10.0 * slope), (10.0, -1.0), (0.0, -1.0)])
}
