use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_PI_6, PI};
use std::sync::Arc;

const WIDTH: f64 = 10.0;

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = dot(v, v).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn square_to(v: [f64; 3], axis: [f64; 3]) -> [f64; 3] {
    unit(add(v, axis, -dot(v, axis)))
}

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn lemon(x: [f64; 3], y: [f64; 3], z: [f64; 3]) -> Result<Shape, Refusal> {
    let along = unit(sub(y, x));
    let out = square_to(sub(z, x), along);
    let mid = add(x, sub(y, x), 0.5);
    let center = add(mid, out, -WIDTH * 3.0_f64.sqrt() / 2.0);
    let norm = unit(cross(out, along));
    let ax = Ax2::new(
        pnt(center),
        Dir::new(norm[0], norm[1], norm[2])?,
        Dir::new(out[0], out[1], out[2])?,
    )?;
    let circ = Arc::new(Curve::Circle(Circle::new(ax, WIDTH)?));
    let arc_edge = MakeEdge::curve_params(&circ, -FRAC_PI_6, FRAC_PI_6)?
        .edge()?
        .clone();
    let chord = MakeEdge::from_points(&pnt(y), &pnt(x))?.edge()?.clone();
    let wire = MakeWire::from_edges(&[arc_edge, chord])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax))));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let mut solid = revolve(
        face.as_shape(),
        Ax1::new(pnt(x), Dir::new(along[0], along[1], along[2])?),
        2.0 * PI,
    )?;
    if occt_gprop::volume_properties(&solid, false, false)?.mass() < 0.0 {
        solid = solid.reversed();
    }
    Ok(solid)
}

fn wedge(x: [f64; 3], y: [f64; 3], z: [f64; 3], w: [f64; 3]) -> Result<Shape, Refusal> {
    let along = unit(sub(y, x));
    let away_z = square_to(sub(x, z), along);
    let away_w = square_to(sub(x, w), along);
    let start = add(x, along, -30.0);
    let tri = polygon_face(&[
        pnt(start),
        pnt(add(start, away_z, 40.0)),
        pnt(add(start, away_w, 40.0)),
    ])?;
    extrude(
        tri.as_shape(),
        Vec3::new(70.0 * along[0], 70.0 * along[1], 70.0 * along[2]),
    )
}

fn unwrap_single_solid(shape: Shape) -> Shape {
    if shape.shape_type() == ShapeEnum::Compound {
        let mut ex = Explorer::find(&shape, ShapeEnum::Solid);
        if ex.more() {
            let only = ex.current().clone();
            ex.next();
            if !ex.more() {
                return only;
            }
        }
    }
    shape
}

fn ensure_solid(shape: Shape) -> Result<Shape, Refusal> {
    if shape.shape_type() == ShapeEnum::Shell {
        let mut solid = MakeSolid::from_shells(&[Shell::from_shape_unchecked(shape)])?
            .solid()
            .clone();
        if let Ok(vp) = occt_gprop::volume_properties(solid.as_shape(), false, false) {
            if vp.mass() < 0.0 {
                solid = solid.reversed();
            }
        }
        return Ok(solid.into_shape());
    }
    Ok(shape)
}

pub fn build() -> Result<Shape, Refusal> {
    let s3 = 3.0_f64.sqrt();
    let corners = [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [5.0, 5.0 * s3, 0.0],
        [5.0, 5.0 * s3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt()],
    ];
    let mut solid = sphere(pnt(corners[0]), WIDTH)?;
    for &c in &corners[1..] {
        solid = common(&solid, &sphere(pnt(c), WIDTH)?)?;
    }
    for (i, j) in [(0usize, 1usize), (0, 2), (0, 3)] {
        let others: Vec<usize> = (0..4).filter(|&n| n != i && n != j).collect();
        let bite = cut(
            &wedge(corners[i], corners[j], corners[others[0]], corners[others[1]])?,
            &lemon(corners[i], corners[j], corners[others[0]])?,
        )?;
        solid = cut(&solid, &bite)?;
    }
    let body = unwrap_single_solid(solid);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &body,
        1.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the Meissner body".into());
    }
    ensure_solid(maker.shape().clone())
}
