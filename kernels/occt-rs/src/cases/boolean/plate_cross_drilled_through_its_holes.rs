use crate::helpers::{box_corners, cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const LENGTH: f64 = 14.0;
const WIDTH: f64 = 8.0;
const THICKNESS: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    let mut plate = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(LENGTH, WIDTH, THICKNESS))?;
    for &x in &[3.5, 10.5] {
        let drill = cylinder(
            Ax2::from_pnt_dir(Pnt::new(x, 4.0, -1.0), gp::DZ),
            1.25,
            THICKNESS + 2.0,
        )?;
        plate = cut(&plate, &drill)?;
    }
    let bore = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-1.0, 4.5, 2.0), gp::DX),
        1.4,
        LENGTH + 2.0,
    )?;
    cut(&plate, &bore)
}
