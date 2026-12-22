use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::MakePipeShell;
use occt_brepfill::TransitionMode;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

const RUN: f64 = 40.0;
const HALF_SIDE: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let turn = 120.0_f64.to_radians();
    let path = MakePolygon::from_points(
        &[
            Pnt::new(0.0, 0.0, 0.0),
            Pnt::new(RUN, 0.0, 0.0),
            Pnt::new(RUN + RUN * turn.cos(), RUN * turn.sin(), 0.0),
        ],
        false,
    )?
    .wire()?
    .clone();

    let h = HALF_SIDE;
    let square = MakePolygon::from_points(
        &[
            Pnt::new(0.0, -h, -h),
            Pnt::new(0.0, h, -h),
            Pnt::new(0.0, h, h),
            Pnt::new(0.0, -h, h),
        ],
        true,
    )?
    .wire()?
    .clone();

    let mut pipe = MakePipeShell::new(&path);
    pipe.set_mode_binormal(&Dir::new(0.0, 0.0, 1.0)?)?;
    pipe.set_transition_mode(TransitionMode::Right);
    pipe.add(square.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the section round the corner".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept section did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
