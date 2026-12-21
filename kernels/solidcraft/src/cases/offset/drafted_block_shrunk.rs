//! The block on the rectangle from (−20, −15, 0) to (20, 15, 0), 20 tall, its four sides drafted
//! 3° about its floor (SolidCraft's Draft, `draft`, pull +z), shrunk by 1/2: every point at least
//! 1/2 inside it, SolidCraft's offset of the whole solid inward (`offset_solid`, rounded).
use crate::solids::*;

/// The block on the rectangle (±`x`, ±`y`), `height` tall, its four sides drafted `degrees` about
/// the floor, each picked by its middle.
pub fn drafted_block(x: f64, y: f64, height: f64, degrees: f64) -> R<Body> {
    let block = block((-x, -y, 0.0), (x, y, height))?;
    let h = height / 2.0;
    let sides = [v3(x, 0.0, h), v3(-x, 0.0, h), v3(0.0, y, h), v3(0.0, -y, h)];
    solidcraft_kernel::draft(&block, &sides, &Plane::XY, Vec3::Z, degrees.to_radians())
}

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&drafted_block(20.0, 15.0, 20.0, 3.0)?, -0.5, true)
}
