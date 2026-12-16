//! The upper half of the ring torus about the z axis whose tube has radius 4 about the circle of
//! radius 10, its flat the ring 6 ≤ r ≤ 14 at z = 0; the flat then moved 2 out of the solid, to
//! z = −2, the torus running on along its own surface until it meets the plane there, in the
//! circles of radius 10 ± 2√3.
use crate::sketch::deleted_through;
use cad_kernel::build::{kept, torus};
use cad_kernel::geom::V;
use cad_kernel::topo::Brep;

const UP: V = [0., 0., 1.];
const MOVE: f64 = 2.;

pub fn build() -> Result<Brep, String> {
    let half = kept(&torus([0., 0., 0.], UP, 10., 4.)?, [0., 0., 0.], UP, 0.)?;
    // cad-kernel moves no face of a solid. The flat moved outward is the flat taken out, the torus
    // beside it run on along its own surface to close the gap (`defeature::deleted`), and the
    // solid then cut by the flat's plane at its new place.
    let whole = deleted_through(&half, &[[10., 0., 0.]])?;
    Ok(kept(&whole, [0., 0., -MOVE], UP, 0.)?)
}
