use crate::helpers::*;
use crate::Refusal;
use occt_bop::Fuse;
use occt_gp::{Pnt, Vec3};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum};

const CORNER: (f64, f64, f64) = (0.0, 0.0, 0.0);
const FAR_CORNER: (f64, f64, f64) = (10.0, 6.0, 4.0);
const SLIDE: (f64, f64, f64) = (8.0, 5.0, 3.0);

pub fn build() -> Result<Shape, Refusal> {
    let start = box_corners(
        Pnt::new(CORNER.0, CORNER.1, CORNER.2),
        Pnt::new(FAR_CORNER.0, FAR_CORNER.1, FAR_CORNER.2),
    )?;
    let end = box_corners(
        Pnt::new(CORNER.0 + SLIDE.0, CORNER.1 + SLIDE.1, CORNER.2 + SLIDE.2),
        Pnt::new(
            FAR_CORNER.0 + SLIDE.0,
            FAR_CORNER.1 + SLIDE.1,
            FAR_CORNER.2 + SLIDE.2,
        ),
    )?;

    let ex_shell = Explorer::find(&start, ShapeEnum::Shell);
    if !ex_shell.more() {
        return Err("box has no shell".into());
    }
    let prism = extrude(ex_shell.current(), Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2))?;

    let mut tools = Vec::new();
    let mut ex_solid = Explorer::find(&prism, ShapeEnum::Solid);
    while ex_solid.more() {
        tools.push(ex_solid.current().clone());
        ex_solid.next();
    }
    tools.push(end);

    let fuse_op = Fuse::new_multi(vec![start], tools);
    if !fuse_op.is_done() {
        return Err("Fuse declined the faces' sweeps and the box at each end".into());
    }
    Ok(fuse_op.shape().clone())
}
