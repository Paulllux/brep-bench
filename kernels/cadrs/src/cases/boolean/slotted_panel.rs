//! A panel from the origin to (200, 120, 3) with 108 slots right through it, 12 columns 16 apart and 9 rows 12
//! apart, each slot 12 long and 4 wide with round ends; cut one after another.
use crate::bench::{arc, block, cut, extrude, p2, p3};
use crate::Refusal;
use cadrs_kernel::{BodyId, Curve2, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let mut panel = block(k, p3(0.0, 0.0, 0.0), p3(200.0, 120.0, 3.0))?;
    for i in 0..12 {
        for j in 0..9 {
            let (x, y) = (12.0 + 16.0 * i as f64, 12.0 + 12.0 * j as f64);
            let outline = Loop::new(vec![
                Curve2::line(p2(x - 4.0, y - 2.0), p2(x + 4.0, y - 2.0)),
                arc(p2(x + 4.0, y), 2.0, -90.0, 180.0),
                Curve2::line(p2(x + 4.0, y + 2.0), p2(x - 4.0, y + 2.0)),
                arc(p2(x - 4.0, y), 2.0, 90.0, 180.0),
            ]);
            let slot = extrude(k, &Profile::of(Plane::xy(-1.0), vec![outline]), 5.0)?;
            panel = cut(k, panel, slot)?;
        }
    }
    Ok(panel)
}
