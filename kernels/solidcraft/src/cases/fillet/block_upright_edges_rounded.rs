//! A block `length` × `width` × `height` from the origin, the first `count` of its upright edges,
//! in the order (`length`, `width`), (0, `width`), (0, 0), (`length`, 0), rounded to `round` in one
//! fillet. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`fillet/box-one-edge`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let (count, round) = (param("count", 1.0).round() as usize, param("round", 2.0));
    let block = block((0.0, 0.0, 0.0), (length, width, height))?;
    // each edge picked at its middle
    let edges: Vec<_> = [(length, width), (0.0, width), (0.0, 0.0), (length, 0.0)]
        .iter()
        .take(count)
        .map(|&(x, y)| v3(x, y, height / 2.0))
        .collect();
    solidcraft_kernel::fillet(&block, &edges, round)
}
