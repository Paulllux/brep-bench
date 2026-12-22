use crate::helpers::{box_from_origin, cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const LENGTH: f64 = 100.0;
const WIDTH: f64 = 20.0;
const THICKNESS: f64 = 10.0;
const HOLE_RADIUS: f64 = 2.0;
const HOLE_Y: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let mut plate = box_from_origin(LENGTH, WIDTH, THICKNESS)?;
    for i in 1..=9 {
        let x = (i * 10) as f64;
        let axis = Ax2::from_pnt_dir(Pnt::new(x, HOLE_Y, -1.0), gp::DZ);
        let drill = cylinder(axis, HOLE_RADIUS, THICKNESS + 2.0)?;
        plate = cut(&plate, &drill)?;
    }
    Ok(plate)
}
