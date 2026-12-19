//! The box from the origin to (`length`, `width`, `height`), its four sides drafted about the
//! plane z = `neutral` until they make `slope` degrees with the floor: a draft of 90 − `slope`
//! degrees, inward as they rise (outward past 90). Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`draft/box-four-sides`).
use crate::params::param;
use crate::sketch::{drafted_through, rectangle};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 12.), param("height", 10.));
    let (neutral, draft) = (param("neutral", 0.), (90. - param("slope", 85.)).to_radians());
    // cad-kernel drafts a profile as it extrudes it, not a solid's faces: the box's section at
    // the neutral plane, swept down to the floor and up to the top with its sides leaning inward
    // as they rise. About the floor's own plane that is the floor swept up, tapered from z = 0.
    let section = rectangle([0., 0.], [length, width], neutral);
    drafted_through(&section, neutral, height - neutral, draft)
}
