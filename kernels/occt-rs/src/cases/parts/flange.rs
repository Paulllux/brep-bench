use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const PLATE_RADIUS: f64 = 32.0;
const PLATE_TOP: f64 = 6.0;
const HUB_RADIUS: f64 = 15.0;
const HUB_TOP: f64 = 16.0;
const BORE_RADIUS: f64 = 8.0;
const BOLT_CIRCLE: f64 = 24.0;
const BOLT_RADIUS: f64 = 3.0;
const BOLTS: usize = 6;

fn cyl_at(x: f64, y: f64, z0: f64, radius: f64, height: f64) -> Result<Shape, Refusal> {
    cylinder(Ax2::from_pnt_dir(Pnt::new(x, y, z0), Dir::DZ), radius, height)
}

pub fn build() -> Result<Shape, Refusal> {
    let plate = cyl_at(0.0, 0.0, 0.0, PLATE_RADIUS, PLATE_TOP)?;
    let hub = cyl_at(0.0, 0.0, PLATE_TOP, HUB_RADIUS, HUB_TOP - PLATE_TOP)?;
    let mut flange = fuse(&plate, &hub)?;

    // The bore and the holes run 1 past the faces they go through.
    let bore = cyl_at(0.0, 0.0, -1.0, BORE_RADIUS, HUB_TOP + 2.0)?;
    flange = cut(&flange, &bore)?;

    for i in 0..BOLTS {
        let angle = (60.0 * i as f64).to_radians();
        let hole = cyl_at(
            BOLT_CIRCLE * angle.cos(),
            BOLT_CIRCLE * angle.sin(),
            -1.0,
            BOLT_RADIUS,
            PLATE_TOP + 2.0,
        )?;
        flange = cut(&flange, &hole)?;
    }
    Ok(flange)
}
