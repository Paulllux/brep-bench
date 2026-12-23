//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, grooved by a torus turned about the z axis from −140° to +140°: about (5, 0, 0), its
//! axis along (0, sin 25°, cos 25°), the circle through its tube's centres of radius 2.5, its tube
//! of radius 2.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: the torus's
//! axis is skew to the turn's, and a torus so turned sweeps the revolve of a shadow whose edge is
//! an envelope and none of its circles. What it lacks computed here would be geometry made outside
//! the kernel.
use super::drum_swung_partway_into_ring_sector::ring_sector;
use crate::solids::*;

pub fn build() -> R<Body> {
    // the kernel's torus stands about the vertical; a turn by −25° about +x leans its axis toward +y
    let centre = v3(5.0, 0.0, 0.0);
    let upright = solidcraft_kernel::torus(centre, 2.5, 2.0)?;
    let cutter = solidcraft_kernel::transform(&upright, Vec3::ZERO, centre, Vec3::X, -25f64.to_radians())?;
    cut(&ring_sector()?, &swung(&cutter, -140.0, 140.0)?)
}
