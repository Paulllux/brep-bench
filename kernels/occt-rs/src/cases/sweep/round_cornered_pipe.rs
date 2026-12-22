use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::MakePipeShell;
use occt_brepfill::TransitionMode;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const RUN: f64 = 30.0;
const RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let path = MakePolygon::from_points(
        &[
            Pnt::new(-RUN, 0.0, 0.0),
            Pnt::new(0.0, 0.0, 0.0),
            Pnt::new(0.0, RUN, 0.0),
        ],
        false,
    )?
    .wire()?
    .clone();

    let section = circle_wire(
        Ax2::from_pnt_dir(Pnt::new(-RUN, 0.0, 0.0), Dir::new(1.0, 0.0, 0.0)?),
        RADIUS,
    )?;

    let mut pipe = MakePipeShell::new(&path);
    pipe.set_transition_mode(TransitionMode::Round);
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle round the corner".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept pipe did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
