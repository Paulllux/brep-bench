use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BezierSurface, HSurface, Surface};
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_topo::Shape;
use std::sync::Arc;

const SIDE: f64 = 20.0;
const HEIGHTS: [[f64; 4]; 4] = [
    [4.0, 6.0, 7.0, 5.0],
    [6.0, 14.0, 12.0, 7.0],
    [5.0, 13.0, 16.0, 8.0],
    [3.0, 6.0, 8.0, 6.0],
];
const HOLE_X: f64 = 12.0;
const HOLE_Y: f64 = 8.0;
const HOLE_RADIUS: f64 = 3.0;

fn dome_block() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(16);
    for (i, row) in HEIGHTS.iter().enumerate() {
        for (j, &z) in row.iter().enumerate() {
            poles.push(Pnt::new(SIDE * i as f64 / 3.0, SIDE * j as f64 / 3.0, z));
        }
    }
    let surf: HSurface = Arc::new(Surface::Bezier(BezierSurface::new(&poles, 4)?));
    let top = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let column = extrude(top.as_shape(), Vec3::new(0.0, 0.0, -2.0 * SIDE))?;
    let floor_up = box_corners(
        Pnt::new(-1.0, -1.0, 0.0),
        Pnt::new(SIDE + 1.0, SIDE + 1.0, 2.0 * SIDE),
    )?;
    common(&column, &floor_up)
}

pub fn build() -> Result<Shape, Refusal> {
    let drill = cylinder(
        Ax2::from_pnt_d(Pnt::new(HOLE_X, HOLE_Y, -5.0), D::Z),
        HOLE_RADIUS,
        2.0 * SIDE,
    )?;
    cut(&dome_block()?, &drill)
}
