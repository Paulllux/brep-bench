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
    let below = box_at(Pnt::new(-20.0, -20.0, -20.0), 40.0, 40.0, 23.0)?;
    let cut_ball = common(&ball, &below)?;
    let rho = 98.0 / 25.0 + 9.0 * 11.0_f64.sqrt() / 50.0;
    let z = 147.0 / 50.0 - 6.0 * 11.0_f64.sqrt() / 25.0;
    let drop = 10.0 * (3.0 - z) / rho;
    cut_by_revolved(&cut_ball, &[(0.0, 3.0), (10.0, 3.0 - drop), (10.0, 6.0), (0.0, 6.0)])
}
