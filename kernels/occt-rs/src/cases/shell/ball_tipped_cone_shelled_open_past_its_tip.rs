use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

fn ball_tipped_cone() -> Result<Shape, Refusal> {
    let root = 5.0_f64.sqrt();
    let ax = Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ, Dir::DX)?;
    let frustum = cone(ax, 6.0, 2.0 / root, 12.0 - 4.0 / root)?;
    let tip = sphere(Pnt::new(0.0, 0.0, 12.0 - root), 1.0)?;
    fuse(&frustum, &tip)
}

fn upright_cone(z: f64, height: f64) -> Result<Shape, Refusal> {
    let ax = Ax2::new(Pnt::new(0.0, 0.0, z), Dir::DZ, Dir::DX)?;
    cone(ax, height / 2.0, 0.0, height)
}

pub fn build() -> Result<Shape, Refusal> {
    let solid = ball_tipped_cone()?;
    let height = 12.0 - 1.5 * 5.0_f64.sqrt();
    let cavity = upright_cone(-1.0, height + 1.0)?;
    cut(&solid, &cavity)
}
