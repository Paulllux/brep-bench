//! The box from the origin to (20, 14, 10), its corner at the origin cut off by the plane through
//! (6, 0, 0), (0, 4, 0) and (0, 0, 2), all fifteen of its edges rounded to 3.0 in one fillet: the cut's
//! triangle shrinks to the point where the corner's ball touches it,
//! each edge selected by its middle.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, split_solid_by_plane, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 20.0, 14.0, 10.0)?;
    let (_corner, block) = split_solid_by_plane(&block, p(6.0, 0.0, 0.0), p(1.0 / 6.0, 1.0 / 4.0, 1.0 / 2.0))?;
    let middles = [
        // the cut's three edges
        p(3.0, 2.0, 0.0), p(0.0, 2.0, 1.0), p(3.0, 0.0, 1.0),
        // the box's edges at the cut corner, each from the cut to the far corner
        p(13.0, 0.0, 0.0), p(0.0, 9.0, 0.0), p(0.0, 0.0, 6.0),
        // the box's other nine
        p(10.0, 14.0, 0.0), p(10.0, 0.0, 10.0), p(10.0, 14.0, 10.0),
        p(20.0, 7.0, 0.0), p(0.0, 7.0, 10.0), p(20.0, 7.0, 10.0),
        p(20.0, 0.0, 5.0), p(0.0, 14.0, 5.0), p(20.0, 14.0, 5.0),
    ];
    Ok(fillet_edges(&block, &middles, None, 3.0, false, None)?)
}
