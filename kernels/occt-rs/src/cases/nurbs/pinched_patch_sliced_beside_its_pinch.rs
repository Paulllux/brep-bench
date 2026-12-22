use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BezierSurface, HSurface, Surface};
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};
use std::sync::Arc;

const TOLERANCE: f64 = 1e-9;
const XS: [f64; 4] = [-1.0, 1.0, -1.0, 1.0];
const SS: [f64; 4] = [-1.0, -1.0 / 3.0, 1.0 / 3.0, 1.0];

fn bezier(rows: &[Vec<(f64, f64, f64)>]) -> Result<BezierSurface, Refusal> {
    let nb_v = rows[0].len();
    let mut poles = Vec::with_capacity(rows.len() * nb_v);
    for row in rows {
        for &(x, y, z) in row {
            poles.push(Pnt::new(x, y, z));
        }
    }
    Ok(BezierSurface::new(&poles, nb_v)?)
}

fn poles_of(surf: &BezierSurface) -> Result<Vec<Vec<(f64, f64, f64)>>, Refusal> {
    let nu = surf.nb_u_poles();
    let nv = surf.nb_v_poles();
    let mut rows = Vec::with_capacity(nu as usize);
    for i in 1..=nu {
        let mut row = Vec::with_capacity(nv as usize);
        for j in 1..=nv {
            row.push(surf.pole(i, j)?.coord());
        }
        rows.push(row);
    }
    Ok(rows)
}

fn under(rows: &[Vec<(f64, f64, f64)>], us: (f64, f64), vs: (f64, f64)) -> Result<Shape, Refusal> {
    let patch = bezier(rows)?;
    let patch_surf: HSurface = Arc::new(Surface::Bezier(patch.clone()));
    let top = MakeFace::surface_bounds(&patch_surf, us.0, us.1, vs.0, vs.1, TOLERANCE)?
        .face_result()?
        .clone();

    let mut part = patch;
    part.segment(us.0, us.1, vs.0, vs.1)?;
    let part_rows = poles_of(&part)?;

    let floor_rows: Vec<Vec<(f64, f64, f64)>> = part_rows
        .iter()
        .map(|row| row.iter().map(|&(x, y, _)| (x, y, 0.0)).collect())
        .collect();
    let floor_surf: HSurface = Arc::new(Surface::Bezier(bezier(&floor_rows)?));
    let floor = MakeFace::surface(&floor_surf, TOLERANCE)?
        .face_result()?
        .clone();

    let rims: Vec<Vec<(f64, f64, f64)>> = vec![
        part_rows[0].clone(),
        part_rows[part_rows.len() - 1].clone(),
        part_rows.iter().map(|r| r[0]).collect(),
        part_rows.iter().map(|r| r[r.len() - 1]).collect(),
    ];

    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    sewing.add(top.as_shape())?;
    sewing.add(floor.as_shape())?;
    for rim in rims {
        let wall_rows: Vec<Vec<(f64, f64, f64)>> = rim
            .iter()
            .map(|&(x, y, z)| vec![(x, y, 0.0), (x, y, z)])
            .collect();
        let wall_surf: HSurface = Arc::new(Surface::Bezier(bezier(&wall_rows)?));
        let wall = MakeFace::surface(&wall_surf, TOLERANCE)?
            .face_result()?
            .clone();
        sewing.add(wall.as_shape())?;
    }
    sewing.perform()?;

    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err("Sewing made no shell of the block's faces".into());
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn beyond(
    origin: (f64, f64, f64),
    normal: (f64, f64, f64),
    along: (f64, f64, f64),
    reach: f64,
) -> Result<Shape, Refusal> {
    let n = Dir::new(normal.0, normal.1, normal.2)?;
    let a = Dir::new(along.0, along.1, along.2)?;
    let across = Vec3::from_dir(&n).crossed(&Vec3::from_dir(&a));
    let shift = Vec3::from_dir(&a)
        .multiplied(-reach / 2.0)
        .added(&across.multiplied(-reach / 2.0));
    let corner = Pnt::new(origin.0, origin.1, origin.2).translated(&shift);
    box_axes(Ax2::new(corner, n, a)?, reach, reach, reach)
}

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Vec<(f64, f64, f64)>> = XS
        .iter()
        .zip(SS.iter())
        .map(|(&xi, &si)| {
            XS.iter()
                .zip(SS.iter())
                .map(|(&xj, &sj)| (xi, xj, 0.5 + si * sj))
                .collect()
        })
        .collect();
    let block = under(&poles, (11.0 / 20.0, 1.0), (11.0 / 20.0, 1.0))?;
    let past = beyond(
        (0.5, 0.5 + 13.0 / 250.0, 0.0),
        (-1.0, 1.0, 0.1),
        (1.0, 1.0, 0.0),
        10.0,
    )?;
    cut(&block, &past)
}
