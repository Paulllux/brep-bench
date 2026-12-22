use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BezierSurface, HSurface, Surface};
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, Shell};
use std::sync::Arc;

const PLANE_Z: f64 = 4.0;
const FIRST_LOW: (f64, f64, f64) = (0.0, 0.0, 0.0);
const FIRST_HIGH: (f64, f64, f64) = (10.0, 10.0, 4.0);
const FIRST_XS: [f64; 4] = [0.0, 2.0, 7.0, 10.0];
const FIRST_YS: [f64; 4] = [0.0, 4.0, 5.0, 10.0];
const SECOND_LOW: (f64, f64, f64) = (5.0, 3.0, 4.0);
const SECOND_HIGH: (f64, f64, f64) = (15.0, 13.0, 7.0);
const SECOND_XS: [f64; 3] = [5.0, 12.0, 15.0];
const SECOND_YS: [f64; 3] = [3.0, 4.0, 13.0];

fn patch(xs: &[f64], ys: &[f64]) -> Result<Face, Refusal> {
    let mut poles = Vec::with_capacity(xs.len() * ys.len());
    for &x in xs {
        for &y in ys {
            poles.push(Pnt::new(x, y, PLANE_Z));
        }
    }
    let surf: HSurface = Arc::new(Surface::Bezier(BezierSurface::new(&poles, ys.len())?));
    Ok(MakeFace::surface(&surf, 1e-9)?.face_result()?.clone())
}

fn slab(
    low: (f64, f64, f64),
    high: (f64, f64, f64),
    patched: Face,
) -> Result<Shape, Refusal> {
    let xs = [low.0, high.0];
    let ys = [low.1, high.1];
    let zs = [low.2, high.2];
    let pt = |i: usize, j: usize, k: usize| Pnt::new(xs[i], ys[j], zs[k]);

    let loops: [[(usize, usize, usize); 4]; 6] = [
        [(0, 0, 0), (0, 1, 0), (0, 1, 1), (0, 0, 1)],
        [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)],
        [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)],
        [(0, 1, 0), (1, 1, 0), (1, 1, 1), (0, 1, 1)],
        [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)],
        [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)],
    ];

    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    sewing.add(patched.as_shape())?;
    for lp in &loops {
        let pts: Vec<Pnt> = lp.iter().map(|&(i, j, k)| pt(i, j, k)).collect();
        if pts.iter().all(|p| (p.z() - PLANE_Z).abs() < 1e-12) {
            continue;
        }
        sewing.add(polygon_face(&pts)?.as_shape())?;
    }
    sewing.perform()?;

    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err("Sewing made no shell of a slab's faces".into());
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let first = slab(FIRST_LOW, FIRST_HIGH, patch(&FIRST_XS, &FIRST_YS)?)?;
    let second = slab(SECOND_LOW, SECOND_HIGH, patch(&SECOND_XS, &SECOND_YS)?)?;
    fuse(&first, &second)
}
