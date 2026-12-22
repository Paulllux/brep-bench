use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const CORNER: (f64, f64, f64) = (0.0, -5.0, 0.0);
const OPPOSITE: (f64, f64, f64) = (80.0, 5.0, 40.0);
const HOLE_RADIUS: f64 = 8.0;
const HOLE_X: f64 = 60.0;
const HOLE_Z: f64 = 20.0;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(
        Pnt::new(CORNER.0, CORNER.1, CORNER.2),
        Pnt::new(OPPOSITE.0, OPPOSITE.1, OPPOSITE.2),
    )?;
    // The drill runs along +y from y = -6 to y = 6, 1 past both faces.
    let axis = Ax2::from_pnt_dir(Pnt::new(HOLE_X, CORNER.1 - 1.0, HOLE_Z), Dir::DY);
    let drill = cylinder(axis, HOLE_RADIUS, OPPOSITE.1 - CORNER.1 + 2.0)?;
    cut(&plate, &drill)
}
