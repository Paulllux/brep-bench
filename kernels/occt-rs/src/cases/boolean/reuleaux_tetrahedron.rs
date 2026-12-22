use crate::helpers::{common, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let s3 = 3.0_f64.sqrt();
    let centers = [
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(10.0, 0.0, 0.0),
        Pnt::new(5.0, 5.0 * s3, 0.0),
        Pnt::new(5.0, 5.0 * s3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt()),
    ];
    let mut solid = sphere(centers[0], RADIUS)?;
    for &center in &centers[1..] {
        solid = common(&solid, &sphere(center, RADIUS)?)?;
    }
    Ok(solid)
}
