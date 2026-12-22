//! The half of the regular tetrahedron A (10, 10, 10), B (10, −10, −10), C (−10, 10, −10),
//! D (−10, −10, 10) below the bilinearly blended Coons patch of its edges AB, BD, DC and CA: the
//! kernel's boundary surface of two edges each way, those on y = −10 and y = 10 (along +x) and those
//! on x = −10 and x = 10 (along +y), stitched to the flat faces ABC and BCD.
use crate::solids::*;
use solidcore_record::Seg2;
use solidcraft_kernel::{boundary_surface, patch_region, stitch, BoundaryCurve, Continuity, CurveSource};

/// The straight edge from height `z0` to `z1` over the 20 long side from `origin` along `along`.
fn edge<'a>(label: &str, origin: Vec3, along: Vec3, z0: f64, z1: f64) -> BoundaryCurve<'a> {
    let plane = Plane { origin, x: along, y: Vec3::Z };
    let segs = vec![Seg2::Line { a: v2(0.0, z0), b: v2(20.0, z1) }];
    BoundaryCurve { label: label.into(), source: CurveSource::Sketch { plane, segs }, continuity: Continuity::G0, strength: 1.0 }
}

/// The flat triangle `p`, `q`, `r`.
fn triangle(p: Vec3, q: Vec3, r: Vec3) -> R<Body> {
    let flat = || KernelError::Invalid("a triangle of no area".into());
    let x = (q - p).normalized().ok_or_else(flat)?;
    let up = (r - p) - x * (r - p).dot(x);
    let y = up.normalized().ok_or_else(flat)?;
    let region = polygon(&[(0.0, 0.0), ((q - p).dot(x), 0.0), ((r - p).dot(x), (r - p).dot(y))]);
    patch_region(&Plane { origin: p, x, y }, &region)
}

pub fn build() -> Result<Body, crate::Refusal> {
    let (south, north) = (v3(-10.0, -10.0, 0.0), v3(-10.0, 10.0, 0.0));
    let (west, east) = (south, v3(10.0, -10.0, 0.0));
    let patch = boundary_surface(
        &[edge("DB", south, Vec3::X, 10.0, -10.0), edge("CA", north, Vec3::X, -10.0, 10.0)],
        &[edge("DC", west, Vec3::Y, 10.0, -10.0), edge("BA", east, Vec3::Y, -10.0, 10.0)],
    )?;
    let (a, b) = (v3(10.0, 10.0, 10.0), v3(10.0, -10.0, -10.0));
    let (c, d) = (v3(-10.0, 10.0, -10.0), v3(-10.0, -10.0, 10.0));
    Ok(stitch(&[&patch, &triangle(a, b, c)?, &triangle(b, c, d)?], 1e-6)?)
}
