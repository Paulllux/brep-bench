//! A block `length` × `width` × `height` at the origin, its twelve edges rounded to `round`, shrunk
//! by `shrink`: every point at least `shrink` inside it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given.
use crate::params::param;
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 10.0), param("width", 8.0), param("height", 6.0));
    let (round, shrink) = (param("round", 1.0), param("shrink", 2.0));
    let mut block = make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    if round > 0.0 {
        let (x, y, z) = (length / 2.0, width / 2.0, height / 2.0);
        let mut middles: Vec<Vec3> = Vec::new();
        for a in [0.0, 1.0] {
            for b in [0.0, 1.0] {
                middles.push(p(x, a * width, b * height));
                middles.push(p(a * length, y, b * height));
                middles.push(p(a * length, b * width, z));
            }
        }
        block = fillet_edges(&block, &middles, None, round, false, None)?;
    }
    Ok(parallel(&block, -shrink)?)
}
