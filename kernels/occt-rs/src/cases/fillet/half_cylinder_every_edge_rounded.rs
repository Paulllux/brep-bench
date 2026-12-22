use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;
use std::f64::consts::PI;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const ROUND: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let frame = Ax2::new(Pnt::new(0.0, 0.0, 0.0), gp::DZ, gp::DX)?;
    let bar = MakeOneAxis::cylinder_axes_angle(frame, RADIUS, HEIGHT, PI)?
        .solid()?
        .into_shape();
    let edges = all_edges(&bar);
    fillet_edges(&bar, &edges, ROUND)
}
