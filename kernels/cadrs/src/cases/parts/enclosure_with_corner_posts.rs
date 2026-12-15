//! A block 80 by 50 by 25, its upright edges rounded to radius 6, shelled to a wall 2 thick, open at its top;
//! then in each corner a round post of radius 4 on the axis of the corner's round, from the floor up to
//! z = 20, united with it, and a blind hole of radius 1.5 down each post to z = 10.
use crate::bench::{block, cut, cylinder, p3, union, V3};
use crate::shared::fillet::fillet;
use crate::shared::shell::{shell_inward, Joins};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(-40.0, -25.0, 0.0), p3(40.0, 25.0, 25.0))?;
    let upright = [p3(-40.0, -25.0, 12.5), p3(40.0, -25.0, 12.5), p3(40.0, 25.0, 12.5), p3(-40.0, 25.0, 12.5)];
    let edges = k.edges_at(b, &upright)?;
    let rounded = fillet(k, b, &edges, 6.0)?;
    let mut part = shell_inward(k, rounded, &[p3(0.0, 0.0, 25.0)], 2.0, Joins::Rounded)?;
    let axes = [(-34.0, -19.0), (34.0, -19.0), (34.0, 19.0), (-34.0, 19.0)];
    for (x, y) in axes {
        let post = cylinder(k, p3(x, y, 2.0), V3::z(), 4.0, 18.0)?;
        part = union(k, part, post)?;
    }
    for (x, y) in axes {
        let hole = cylinder(k, p3(x, y, 10.0), V3::z(), 1.5, 11.0)?;
        part = cut(k, part, hole)?;
    }
    Ok(part)
}
