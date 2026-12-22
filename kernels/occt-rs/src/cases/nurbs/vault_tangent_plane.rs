use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const HALF: f64 = 12.0;
const ARCH: [(f64, f64); 3] = [(-12.0, 10.0), (0.0, 26.0), (12.0, 10.0)];
const WEIGHTS: [f64; 3] = [1.0, 3.0 / 5.0, 1.0];
const CROWN: f64 = 16.0;

fn vault() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(6);
    let mut weights = Vec::with_capacity(6);
    for &x in &[-HALF, HALF] {
        for (&(y, z), &w) in ARCH.iter().zip(WEIGHTS.iter()) {
            poles.push(Pnt::new(x, y, z));
            weights.push(w);
        }
    }
    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new_rational(
        &poles,
        &weights,
        3,
        &[0.0, 1.0],
        &[0.0, 1.0],
        &[2, 2],
        &[3, 3],
        1,
        2,
        false,
        false,
    )?));
    let top = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let column = extrude(top.as_shape(), Vec3::new(0.0, 0.0, -100.0))?;
    let floor_up = box_corners(
        Pnt::new(-HALF - 1.0, -HALF - 1.0, 0.0),
        Pnt::new(HALF + 1.0, HALF + 1.0, 50.0),
    )?;
    common(&column, &floor_up)
}

pub fn build() -> Result<Shape, Refusal> {
    let above = box_corners(
        Pnt::new(-2.0 * HALF, -2.0 * HALF, CROWN),
        Pnt::new(2.0 * HALF, 2.0 * HALF, CROWN + 2.0 * HALF),
    )?;
    cut(&vault()?, &above)
}
