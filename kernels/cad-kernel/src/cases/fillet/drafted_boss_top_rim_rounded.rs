//! A plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on the rectangle from (−15, −10) to
//! (15, 10) with its corners rounded to 5, 12 tall, its sides drafted 5° in as they rise (each
//! corner a piece of a cone); the rim of its top, four straight edges and four arcs, one tangent
//! chain, rounded to 3/2: a cylinder along each side and a piece of a torus inside each cone.
use super::drafted_boss_root_rounded::{boss, rim, top_inset};
use crate::sketch::rolled;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    rolled(&boss()?, &rim(17., top_inset()), 1.5)
}
