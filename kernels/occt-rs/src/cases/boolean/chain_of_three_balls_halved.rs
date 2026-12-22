use crate::helpers::{box_corners, cut, fuse, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const BALLS: [((f64, f64, f64), f64); 3] = [
    ((0.0, 0.0, 0.0), 5.0),
    ((7.0, 0.0, 0.0), 4.0),
    ((10.0, 4.0, 0.0), 3.0),
];

pub fn build() -> Result<Shape, Refusal> {
    let mut chain = sphere(Pnt::new(BALLS[0].0 .0, BALLS[0].0 .1, BALLS[0].0 .2), BALLS[0].1)?;
    for &((x, y, z), r) in &BALLS[1..] {
        let ball = sphere(Pnt::new(x, y, z), r)?;
        chain = fuse(&chain, &ball)?;
    }
    let below = box_corners(Pnt::new(-20.0, -20.0, -20.0), Pnt::new(30.0, 30.0, 0.0))?;
    cut(&chain, &below)
}
