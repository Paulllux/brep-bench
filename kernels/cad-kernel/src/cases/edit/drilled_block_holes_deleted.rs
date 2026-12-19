//! The block from the origin to (`length`, `width`, `height`), drilled right through along z by
//! `count` holes of radius `radius` in a row along x, `pitch` apart, centered on the block's
//! middle; the walls of the first `deleted` of them then deleted, the top and the bottom closing
//! over the circles their ends are. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
//! where not given (`edit/hole-deleted`).
//!
//! The drilled block is the box, a `prism`, cut by each drill in turn, a `prism` of a `disc`; each
//! wall is picked by a point on it, and the picked walls deleted together (`defeature::deleted`).
use crate::params::param;
use crate::sketch::{block, deleted_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 10.), param("height", 10.));
    let count = param("count", 1.).round() as usize;
    let deleted = param("deleted", 1.).round() as usize;
    let (radius, pitch) = (param("radius", 3.), param("pitch", 8.));
    // where the k-th hole's axis stands along x: the row centered on the block's middle
    let at = |k: usize| length / 2. + (k as f64 - (count as f64 - 1.) / 2.) * pitch;
    let mut drilled = block([0., 0., 0.], [length, width, height])?;
    for k in 0..count {
        // each drill runs 1 past the floor and the top, each hole its own cut
        let drill = prism(&disc([at(k), width / 2., -1.], [0., 0., 1.], radius), 0., height + 2.)?;
        drilled = combined(&drilled, &drill, Op::Cut, 0.)?;
    }
    // each wall to delete picked by the point of it farthest along x, at mid-height
    let walls: Vec<_> = (0..deleted).map(|k| [at(k) + radius, width / 2., height / 2.]).collect();
    deleted_through(&drilled, &walls)
}
