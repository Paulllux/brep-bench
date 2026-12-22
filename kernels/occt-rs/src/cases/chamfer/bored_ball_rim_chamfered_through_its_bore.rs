use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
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
    let bore = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -10.0), gp::DZ), 2.0, 20.0)?;
    let bored = cut(&ball, &bore)?;
    let low = -21.0_f64.sqrt();
    let rho = 49.0 / 25.0 + 3.0 * 231.0_f64.sqrt() / 50.0;
    let z = 49.0 * 21.0_f64.sqrt() / 50.0 - 3.0 * 11.0_f64.sqrt() / 25.0;
    let widening = (rho - 2.0) / (z - low);
    let radius = |h: f64| 2.0 + widening * (h - low);
    cut_by_revolved(&bored, &[(0.0, -6.0), (radius(-6.0), -6.0), (radius(6.0), 6.0), (0.0, 6.0)])
}
