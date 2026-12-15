//! An L-shaped block 20 high, arms 60 and 40 long and 20 wide, all six corners of its outline rounded to
//! radius 5 and the rim of its bottom rounded to radius 4; shelled inward to a wall 2 thick, open at its
//! top.
use crate::bench::{extrude, p3};
use crate::shared::fillet::{fillet, rounded_polygon};
use crate::shared::shell::{shell_inward, Joins};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Loop, Pick, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let corners = [(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (20.0, 40.0), (0.0, 40.0)];
    let outline = Loop::new(rounded_polygon(&corners, &[5.0; 6]));
    let block = extrude(k, &Profile::of(Plane::xy(0.0), vec![outline]), 20.0)?;
    // one edge of the bottom's rim; the round runs on along its tangent chain
    let edge = k.edge_at(block, p3(30.0, 0.0, 0.0))?;
    let rounded = fillet(k, block, &[edge], 4.0)?;
    shell_inward(k, rounded, &[p3(10.0, 10.0, 20.0)], 2.0, Joins::Rounded)
}
