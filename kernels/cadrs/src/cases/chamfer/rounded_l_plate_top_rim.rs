//! An L-shaped plate 12 thick, arms 60 and 40 long and 20 wide, all six corners of its outline rounded to
//! radius 5; the rim of its top, twelve edges each tangent to the next, chamfered by 2.
use crate::bench::extrude;
use crate::shared::chamfer::chamfer;
use crate::shared::fillet::{edges_at_height, rounded_polygon};
use crate::Refusal;
use cadrs_kernel::{BodyId, ChamferSpec, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let corners = [(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (20.0, 40.0), (0.0, 40.0)];
    let outline = Loop::new(rounded_polygon(&corners, &[5.0; 6]));
    let plate = extrude(k, &Profile::of(Plane::xy(0.0), vec![outline]), 12.0)?;
    let rim = edges_at_height(k, plate, 12.0)?;
    chamfer(k, plate, &rim, ChamferSpec::EqualDistance(2.0))
}
