use crate::helpers::{box_corners, common, extrude};
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BezierSurface, HSurface, Surface};
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const SIDE: f64 = 20.0;
const DEGREE: usize = 15;

fn height(i: usize, j: usize) -> f64 {
    (4 + (3 * i + 5 * j) % 7) as f64
}

pub fn build() -> Result<Shape, Refusal> {
    let n = DEGREE + 1;
    let mut poles = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            poles.push(Pnt::new(
                SIDE * i as f64 / DEGREE as f64,
                SIDE * j as f64 / DEGREE as f64,
                height(i, j),
            ));
        }
    }
    let surf: HSurface = Arc::new(Surface::Bezier(BezierSurface::new(&poles, n)?));
    let top = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let column = extrude(top.as_shape(), Vec3::new(0.0, 0.0, -2.0 * SIDE))?;
    let floor_up = box_corners(
        Pnt::new(-1.0, -1.0, 0.0),
        Pnt::new(SIDE + 1.0, SIDE + 1.0, 2.0 * SIDE),
    )?;
    common(&column, &floor_up)
}
