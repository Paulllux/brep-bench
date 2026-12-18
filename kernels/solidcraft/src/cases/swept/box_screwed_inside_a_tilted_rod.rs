//! `swept/box-screwed-inside-a-rod` turned rigidly about the origin so that the rod's axis is
//! w = (1, 2, 2)/3: the point that case puts at (x, y, z) is here at x·u + y·v + z·w, with
//! u = (2, −2, 1)/3 and v = (2, 1, −2)/3.
//!
//! Built with the kernel's sweep of a solid: the rod and the box drawn as that case draws them and
//! turned into place, then solidcore-ops' `screw_cut` along the screw about the line along w.
use crate::shared::solid_sweep::{frame, screw};
use crate::Refusal;
use solidcore_ops::swept_volume::screw_cut;
use solidcore_ops::{make_box, make_cylinder, Body};

pub fn build() -> Result<Body, Refusal> {
    let u = [2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0];
    let v = [2.0 / 3.0, 1.0 / 3.0, -2.0 / 3.0];
    let w = [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];
    let rod = make_cylinder([0.0; 3], 5.0, 20.0)?;
    rod.transform(&frame(u, v, w))?;
    let cube = make_box([2.5, -0.5, 2.0], [1.0, 1.0, 1.0])?;
    cube.transform(&frame(u, v, w))?;
    Ok(screw_cut(&rod, &cube, &screw([0.0; 3], w, 0.0, 720.0, 4.0))?)
}
