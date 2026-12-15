//! A block 80 by 50 by 25, its upright edges rounded to radius 6, shelled to a wall 2 thick, open at its top;
//! then in each corner a round post of radius 4 on the axis of the corner's round, from the floor up to
//! z = 20, united with it, and a blind hole of radius 1.5 down each post to z = 10.
use crate::solids::boolean::{cut, union};
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-40.0, -25.0, 0.0), 80.0, 50.0, 25.0)?;
    let upright = [p(-40.0, -25.0, 12.5), p(40.0, -25.0, 12.5), p(40.0, 25.0, 12.5), p(-40.0, 25.0, 12.5)];
    let rounded = fillet_edges(&block, &upright, None, 6.0, false, None)?;
    let mut part = shell(&rounded, &[p(0.0, 0.0, 25.0)], 2.0)?;
    let (up, axes) = (p(0.0, 0.0, 1.0), [(-34.0, -19.0), (34.0, -19.0), (34.0, 19.0), (-34.0, 19.0)]);
    for (x, y) in axes {
        part = union(&part, &make_cylinder_brep(p(x, y, 2.0), up, 4.0, 18.0)?)?;
    }
    for (x, y) in axes {
        part = cut(&part, &make_cylinder_brep(p(x, y, 10.0), up, 1.5, 11.0)?)?;
    }
    Ok(part)
}
