//! A lever: a tube about the z axis from z = 0 to 20, of outside radius 12 and bore 8, united with
//! the arm, the box from (0, −5, 5) to (40, 5, 15), which runs from the hub's axis through the
//! tube's wall; then bored again right through with the same radius 8 about the same axis, the
//! cutter's side lying exactly on what is left of the first bore's wall.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

const UP: [f64; 3] = [0., 0., 1.];

pub fn build() -> Result<Brep, String> {
    let hub = prism(&disc([0., 0., 0.], UP, 12.), 0., 20.)?;
    // the first bore's drill runs past both ends
    let drill = || prism(&disc([0., 0., -1.], UP, 8.), 0., 22.);
    let tube = combined(&hub, &drill()?, Op::Cut, 0.)?;
    let lever = combined(&tube, &block([0., -5., 5.], [40., 5., 15.])?, Op::Union, 0.)?;
    // bored again: the same drill, flush with the bore's wall
    Ok(combined(&lever, &drill()?, Op::Cut, 0.)?)
}
