use crate::helpers::{cut, cylinder, rotate};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const DISC_RADIUS: f64 = 20.0;
const BOTTOM: f64 = -5.0;
const TOP: f64 = 0.0;
const HOLE_RADIUS: f64 = 2.0;
const PITCH_RADIUS: f64 = 12.0;
const COUNT: usize = 6;

pub fn build() -> Result<Shape, Refusal> {
    let mut disc = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, BOTTOM), gp::DZ),
        DISC_RADIUS,
        TOP - BOTTOM,
    )?;
    let first = cylinder(
        Ax2::from_pnt_dir(Pnt::new(PITCH_RADIUS, 0.0, BOTTOM - 1.0), gp::DZ),
        HOLE_RADIUS,
        TOP - BOTTOM + 2.0,
    )?;
    for i in 0..COUNT {
        let angle = (i as f64 * 360.0 / COUNT as f64).to_radians();
        let drill = rotate(&first, gp::OZ, angle)?;
        disc = cut(&disc, &drill)?;
    }
    Ok(disc)
}
