//! A panel from the origin to (200, 120, 3) with 108 slots right through it, 12 columns 16 apart and 9 rows 12
//! apart, each slot 12 long and 4 wide with round ends; cut one after another.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_arc, make_box_brep, make_line, BrepSolid};
use std::f64::consts::FRAC_PI_2;

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut panel = make_box_brep(p(0.0, 0.0, 0.0), 200.0, 120.0, 3.0)?;
    let (ex, ey) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    for i in 0..12 {
        for j in 0..9 {
            let (x, y, z) = (12.0 + 16.0 * i as f64, 12.0 + 12.0 * j as f64, -1.0);
            let outline = [
                make_line(p(x - 4.0, y - 2.0, z), p(x + 4.0, y - 2.0, z))?,
                make_arc(p(x + 4.0, y, z), ex, ey, 2.0, -FRAC_PI_2, FRAC_PI_2)?,
                make_line(p(x + 4.0, y + 2.0, z), p(x - 4.0, y + 2.0, z))?,
                make_arc(p(x - 4.0, y, z), ex, ey, 2.0, FRAC_PI_2, 3.0 * FRAC_PI_2)?,
            ];
            panel = cut(&panel, &extrude_profile_brep(&outline, p(0.0, 0.0, 1.0), 5.0)?)?;
        }
    }
    Ok(panel)
}
