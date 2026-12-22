use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const SIDE: f64 = 20.0;
const XS: [f64; 6] = [0.0, 3.0, 7.0, 11.0, 16.0, 20.0];
const YS: [f64; 5] = [0.0, 5.0, 10.0, 15.0, 20.0];
const HEIGHTS: [[f64; 5]; 6] = [
    [3.0, 5.0, 6.0, 5.0, 4.0],
    [5.0, 9.0, 11.0, 8.0, 5.0],
    [6.0, 12.0, 15.0, 10.0, 6.0],
    [4.0, 10.0, 18.0, 9.0, 5.0],
    [5.0, 8.0, 9.0, 7.0, 4.0],
    [2.0, 4.0, 5.0, 4.0, 3.0],
];
const U_KNOTS: [f64; 3] = [0.0, 2.0 / 5.0, 1.0];
const U_MULTS: [i32; 3] = [4, 2, 4];
const V_KNOTS: [f64; 3] = [0.0, 1.0 / 3.0, 1.0];
const V_MULTS: [i32; 3] = [4, 1, 4];
const DEGREE: i32 = 3;

pub fn build() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(XS.len() * YS.len());
    for (i, &x) in XS.iter().enumerate() {
        for (j, &y) in YS.iter().enumerate() {
            poles.push(Pnt::new(x, y, HEIGHTS[i][j]));
        }
    }
    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new(
        &poles,
        YS.len(),
        &U_KNOTS,
        &V_KNOTS,
        &U_MULTS,
        &V_MULTS,
        DEGREE,
        DEGREE,
        false,
        false,
    )?));
    let top = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let column = extrude(top.as_shape(), Vec3::new(0.0, 0.0, -2.0 * SIDE))?;
    let floor_up = box_corners(
        Pnt::new(-1.0, -1.0, 0.0),
        Pnt::new(SIDE + 1.0, SIDE + 1.0, 2.0 * SIDE),
    )?;
    common(&column, &floor_up)
}
