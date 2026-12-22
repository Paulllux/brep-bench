use crate::helpers::{common, cut, extrude, polygon_face, revolve, sphere};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Vec3};
use occt_gprop::volume_properties;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_6, TAU};
use std::sync::Arc;

const WIDTH: f64 = 10.0;

fn corners() -> [[f64; 3]; 4] {
    let s3 = 3.0_f64.sqrt();
    [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [5.0, 5.0 * s3, 0.0],
        [5.0, 5.0 * s3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt()],
    ]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add_scaled(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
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
    unit(add_scaled(v, axis, -dot(v, axis)))
}

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn reuleaux(c: &[[f64; 3]; 4]) -> Result<Shape, Refusal> {
    let mut solid = sphere(pnt(c[0]), WIDTH)?;
    for &p in &c[1..] {
        solid = common(&solid, &sphere(pnt(p), WIDTH)?)?;
    }
    Ok(solid)
}

fn lemon(x: [f64; 3], y: [f64; 3], z: [f64; 3]) -> Result<Shape, Refusal> {
    let along = unit(sub(y, x));
    let out = square_to(sub(z, x), along);
    let mid = add_scaled(x, sub(y, x), 0.5);
    let center = add_scaled(mid, out, -WIDTH * 3.0_f64.sqrt() / 2.0);
    let n = cross(out, along);
    let ax = Ax2::new(
        pnt(center),
        Dir::new(n[0], n[1], n[2])?,
        Dir::new(out[0], out[1], out[2])?,
    )?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax, WIDTH)?));
    let e_arc = MakeEdge::curve_params(&circ, -FRAC_PI_6, FRAC_PI_6)?.edge()?.clone();
    let e_chord = MakeEdge::from_points(&pnt(y), &pnt(x))?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e_arc, e_chord])?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax))));
    let face = MakeFace::surface_wire(&plane, &wire, true)?.face_result()?.clone();
    let mut solid = revolve(
        face.as_shape(),
        Ax1::new(pnt(x), Dir::new(along[0], along[1], along[2])?),
        TAU,
    )?;
    if volume_properties(&solid, false, false)?.mass() < 0.0 {
        solid = solid.reversed();
    }
    Ok(solid)
}

fn wedge(x: [f64; 3], y: [f64; 3], z: [f64; 3], w: [f64; 3]) -> Result<Shape, Refusal> {
    let along = unit(sub(y, x));
    let away_z = square_to(sub(x, z), along);
    let away_w = square_to(sub(x, w), along);
    let start = add_scaled(x, along, -30.0);
    let tri = polygon_face(&[
        pnt(start),
        pnt(add_scaled(start, away_z, 40.0)),
        pnt(add_scaled(start, away_w, 40.0)),
    ])?;
    extrude(
        tri.as_shape(),
        Vec3::new(70.0 * along[0], 70.0 * along[1], 70.0 * along[2]),
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let c = corners();
    let mut solid = reuleaux(&c)?;
    for &(i, j) in &[(0usize, 1usize), (0, 2), (0, 3)] {
        let mut others = [0usize; 2];
        let mut idx = 0;
        for n in 0..4 {
            if n != i && n != j {
                others[idx] = n;
                idx += 1;
            }
        }
        let (x, y, z, w) = (c[i], c[j], c[others[0]], c[others[1]]);
        let bite = cut(&wedge(x, y, z, w)?, &lemon(x, y, z)?)?;
        solid = cut(&solid, &bite)?;
    }
    Ok(solid)
}
