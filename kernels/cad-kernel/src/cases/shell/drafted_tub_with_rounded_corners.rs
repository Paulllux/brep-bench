//! The block on the rectangle from (−20, −15, 0) to (20, 15, 0), its upright edges rounded to 5,
//! 15 tall, its sides drafted 5° outward as they rise (its corner rounds cones), shelled 2 thick
//! inward, open at its top.
use crate::sketch::{faces_through, rounded_rectangle};
use cad_kernel::build::drafted;
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // the rounded floor swept up with its sides tapered outward from z = 0
    let tub = drafted(&rounded_rectangle([-20., -15.], [20., 15.], 5., 0.), 0., 15., -5f64.to_radians())?;
    let open = faces_through(&tub, &[[0., 0., 15.]])?;
    Ok(shelled(&tub, &open, 2., Side::In, Join::Round)?)
}
