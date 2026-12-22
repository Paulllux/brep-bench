use crate::helpers::{fuse, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::TAU;

const COUNT: usize = 12;
const RING: f64 = 10.0;
const RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = |i: usize| -> Result<Shape, Refusal> {
        let a = TAU * i as f64 / COUNT as f64;
        sphere(Pnt::new(RING * a.cos(), RING * a.sin(), 0.0), RADIUS)
    };
    let mut ring = ball(0)?;
    for i in 1..COUNT {
        ring = fuse(&ring, &ball(i)?)?;
    }
    Ok(ring)
}
