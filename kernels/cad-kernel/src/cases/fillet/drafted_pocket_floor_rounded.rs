//! The block from (−30, −25, 0) to (30, 25, 20) less a pocket whose floor, at z = 8, is the
//! rectangle from (−15, −10) to (15, 10) with its corners rounded to 5, its walls leaning 5° out as
//! they rise to the top (each corner a piece of a cone); the rim of its floor, four straight edges
//! and four arcs, one tangent chain, rounded to 2: a cylinder along each side and a piece of a
//! torus in each cone.
use super::drafted_boss_root_rounded::{pocket, rim};
use crate::sketch::rolled;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    rolled(&pocket()?, &rim(8., 0.), 2.)
}
