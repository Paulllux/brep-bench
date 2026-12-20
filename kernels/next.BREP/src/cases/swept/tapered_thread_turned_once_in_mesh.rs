//! The tapered worm from x = 30 to 40, turned by t about its axis and then by −t/30 about z
//! for one turn. The thread cutter makes a gear from a blank. This case needs the sweep itself.
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    Err("next.BREP can test membership in a ThreadTool sweep under TwoTurns but cannot build its solid without a blank".into())
}
