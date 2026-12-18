//! A frustum about the z axis from radius 30 at z = 0 to radius 10 at z = 10, and a ball of
//! radius 10 centred on (0, −10, 0) on its base, its top pole at (0, −10, 10) on the frustum's top rim:
//! the two united.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{cone, sphere};
use cad_kernel::topo::Brep;

const FOOT: f64 = 30.;
const RIM: f64 = 10.;
const HEIGHT: f64 = 10.;
const BALL: f64 = 10.;

pub fn build() -> Result<Brep, String> {
    let frustum = cone([0., 0., 0.], [0., 0., 1.], FOOT, RIM, HEIGHT)?;
    // the ball's poles upright, its seam toward +x, as the case asks
    let ball = sphere([0., -RIM, 0.], [0., 0., 1.], BALL)?;
    Ok(combined(&frustum, &ball, Op::Union, 0.)?)
}
