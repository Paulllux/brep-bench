use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BezierSurface, HSurface, Surface};
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const SIDE: f64 = 20.0;
const HEIGHTS: [[f64; 4]; 4] = [
    [4.0, 6.0, 7.0, 5.0],
    [6.0, 14.0, 12.0, 7.0],
    [5.0, 13.0, 16.0, 8.0],
    [3.0, 6.0, 8.0, 6.0],
];
const SLOPE: f64 = 0.5;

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
    // Box standing on the plane z = 4 + x/2 through (0, 0, 4).
    let normal = Dir::new(-SLOPE, 0.0, 1.0)?;
    let along = Dir::new(1.0, 0.0, SLOPE)?;
    let reach = 3.0 * SIDE;
    let shift = Vec3::from_dir(&along)
        .multiplied(-reach / 2.0)
        .added(&Vec3::new(0.0, -reach / 2.0, 0.0));
    let corner = Pnt::new(0.0, 0.0, 4.0).translated(&shift);
    let above = box_axes(Ax2::new(corner, normal, along)?, reach, reach, reach)?;
    cut(&dome_block()?, &above)
}
