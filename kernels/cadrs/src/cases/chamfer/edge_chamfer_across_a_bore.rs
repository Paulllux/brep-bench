//! A block from the origin to (40, 30, 20) bored right through along z by a hole of radius 4 about the
//! vertical line through (20, 6); then the edge where its front, y = 0, meets its top chamfered by 5 on
//! both faces, the chamfer running on across the bore's mouth.
use crate::bench::{block, cut, cylinder, p3, V3};
use crate::shared::chamfer::chamfer;
use crate::Refusal;
use cadrs_kernel::{BodyId, ChamferSpec, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(0.0, 0.0, 0.0), p3(40.0, 30.0, 20.0))?;
    let bore = cylinder(k, p3(20.0, 6.0, -1.0), V3::z(), 4.0, 22.0)?;
    let bored = cut(k, b, bore)?;
    let edge = k.edge_at(bored, p3(20.0, 0.0, 20.0))?;
    chamfer(k, bored, &[edge], ChamferSpec::EqualDistance(5.0))
}
