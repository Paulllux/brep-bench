//! A block `length` × `width` × `height` from the origin, its edge where x = `length` meets
//! y = `width` rounded to `round`. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where
//! not given (`fillet/box-one-edge`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let round = param("round", 2.0);
    let block = block((0.0, 0.0, 0.0), (length, width, height))?;
    // the edge picked at its middle
    solidcraft_kernel::fillet(&block, &[v3(length, width, height / 2.0)], round)
}
