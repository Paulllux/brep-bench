use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BezierSurface, Surface};
use occt_gp::{Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};
use std::sync::Arc;

const SIDE: f64 = 20.0;
const HEIGHTS: [[f64; 4]; 4] = [
    [4.0, 6.0, 7.0, 5.0],
    [6.0, 14.0, 12.0, 7.0],
    [5.0, 13.0, 16.0, 8.0],
    [3.0, 6.0, 8.0, 6.0],
];

pub fn build() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(16);
    for (i, row) in HEIGHTS.iter().enumerate() {
        for (j, &z) in row.iter().enumerate() {
            poles.push(Pnt::new(SIDE * (i as f64) / 3.0, SIDE * (j as f64) / 3.0, z));
        }
    }
    let surf = Arc::new(Surface::Bezier(BezierSurface::new(&poles, 4)?));
    let dome = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let column = extrude(dome.as_shape(), Vec3::new(0.0, 0.0, -2.0 * SIDE))?;
    let floor_up = box_corners(
        Pnt::new(-1.0, -1.0, 0.0),
        Pnt::new(SIDE + 1.0, SIDE + 1.0, 2.0 * SIDE),
    )?;
    let block = common(&column, &floor_up)?;

    let edges: Vec<_> = all_edges(&block)
        .into_iter()
        .filter(|e| {
            let (v1, v2) = top_exp::vertices(e, false);
            if v1.is_null() || v2.is_null() {
                return false;
            }
            let p1 = bt::pnt(&v1);
            let p2 = bt::pnt(&v2);
            p1.y().abs() < 1e-9 && p1.z() > 1.0 && p2.y().abs() < 1e-9 && p2.z() > 1.0
        })
        .collect();
    fillet_edges(&block, &edges, 1.0)
}
