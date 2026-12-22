use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let length = param_f64("length", 20.0);
    let width = param_f64("width", 10.0);
    let height = param_f64("height", 10.0);
    let tilt = param_f64("tilt", 0.0).to_radians();
    let turn = param_f64("turn", 0.0).to_radians();
    let radius = param_f64("radius", 3.0);
    let x = param_f64("x", 10.0);
    let y = param_f64("y", 5.0);

    let along = (tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
    let reach = (height / 2.0 + radius * tilt.sin()) / tilt.cos() + 1.0;
    let start = Pnt::new(
        x - reach * along.0,
        y - reach * along.1,
        height / 2.0 - reach * along.2,
    );
    let drill = cylinder(
        Ax2::from_pnt_dir(start, Dir::new(along.0, along.1, along.2)?),
        radius,
        2.0 * reach,
    )?;
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(length, width, height))?;
    let drilled_block = cut(&block, &drill)?;
    let wall = nearest_face(
        &drilled_block,
        Pnt::new(x - radius * turn.sin(), y + radius * turn.cos(), height / 2.0),
    )?;
    defeature(&drilled_block, &[wall])
}
