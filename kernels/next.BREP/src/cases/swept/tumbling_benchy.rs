//! The integration boat rolls, pitches and yaws about (0, 0, 15) as that pivot follows a cubic
//! Bézier. The kernel's rigid sweeps take a restricted SolidTool, which cannot carry this boat.
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    Err("next.BREP cannot sweep a trimmed BrepSolid along a cubic path with three simultaneous fixed-axis turns".into())
}
