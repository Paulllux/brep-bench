use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepbuilder2::find_surface::make_face_wire;
use occt_geom::{BezierCurve, Curve};
use occt_gp::{Pnt, Vec3};
use occt_topo::{Edge, Shape};
use std::sync::Arc;

const REACH: f64 = 40.0;
const GUIDE: [[f64; 3]; 4] = [
    [12.0, 3.2, 0.0],
    [18.0, -2.8, 8.0],
    [15.0, 0.2, 19.0],
    [3.0, 12.2, 24.0],
];

fn bezier_edge(pts: &[[f64; 3]]) -> Result<Edge, Refusal> {
    let poles: Vec<Pnt> = pts.iter().map(|&[x, y, z]| Pnt::new(x, y, z)).collect();
    let curve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    let me = MakeEdge::curve(&curve)?;
    Ok(me.edge()?.clone())
}

fn between(curve: &[[f64; 3]], axis: usize, across: [f64; 3]) -> Result<Shape, Refusal> {
    let mirror: Vec<[f64; 3]> = curve
        .iter()
        .map(|&p| {
            let mut m = p;
            m[axis] = -m[axis];
            m
        })
        .collect();

    let mut edges = Vec::with_capacity(4);
    edges.push(bezier_edge(curve)?);
    let last_c = curve[curve.len() - 1];
    let last_m = mirror[mirror.len() - 1];
    if (last_c[0] - last_m[0]).abs() > 1e-12
        || (last_c[1] - last_m[1]).abs() > 1e-12
        || (last_c[2] - last_m[2]).abs() > 1e-12
    {
        edges.push(
            MakeEdge::from_points(
                &Pnt::new(last_c[0], last_c[1], last_c[2]),
                &Pnt::new(last_m[0], last_m[1], last_m[2]),
            )?
            .edge()?
            .clone(),
        );
    }
    let mirror_rev: Vec<[f64; 3]> = mirror.iter().copied().rev().collect();
    edges.push(bezier_edge(&mirror_rev)?);
    edges.push(
        MakeEdge::from_points(
            &Pnt::new(mirror[0][0], mirror[0][1], mirror[0][2]),
            &Pnt::new(curve[0][0], curve[0][1], curve[0][2]),
        )?
        .edge()?
        .clone(),
    );

    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let (_, face_opt) = make_face_wire(&wire, true)?;
    let face = face_opt.ok_or_else(|| Refusal("make_face_wire failed".into()))?;
    let shifted = translate(
        face.as_shape(),
        -REACH * across[0],
        -REACH * across[1],
        -REACH * across[2],
    )?;
    extrude(
        &shifted,
        Vec3::new(2.0 * REACH * across[0], 2.0 * REACH * across[1], 2.0 * REACH * across[2]),
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let seen_along_y: Vec<[f64; 3]> = GUIDE.iter().map(|&[p, _, z]| [p, 0.0, z]).collect();
    let seen_along_x: Vec<[f64; 3]> = GUIDE.iter().map(|&[_, q, z]| [0.0, q, z]).collect();
    let a = between(&seen_along_y, 0, [0.0, 1.0, 0.0])?;
    let b = between(&seen_along_x, 1, [1.0, 0.0, 0.0])?;
    common(&a, &b)
}
