//! What the boolean implementations share: a half-space bounded by a plane, and the Meissner
//! bodies (`boolean/meissner-body-*`, `offset/meissner-body-grown`).
use crate::bench::p;
use crate::shared::geometry::{flat, segment};
use crate::Refusal;
use kentron::boolean;
use kentron::geometry::curve::{Circle, Curve};
use kentron::geometry::surface::{Plane, Surface};
use kentron::math::{Axis, Direction, Frame, Point, Vector};
use kentron::primitives::Sphere;
use kentron::sweep;
use kentron::topology::{Model, Shape};
use kentron::{make, primitives};
use std::f64::consts::TAU;

/// How far the plane's face reaches from `origin` each way: past everything the cases cut.
const REACH: f64 = 1000.0;

/// The half-space bounded by the plane through `origin` with normal `normal`, on the side of it
/// where `reference` lies: kentron's half-space solid on a face of that plane.
pub fn half_space(m: &mut Model, origin: Point, normal: Direction, reference: Point) -> kentron::Result<Shape> {
    let plane = Surface::Plane(Plane::new(origin, normal));
    let face = make::face_on_domain(m, plane, -REACH, REACH, -REACH, REACH)?;
    primitives::half_space(m, face, reference)
}

/// The corners A, B, C, D of the Reuleaux tetrahedron of side 10.
pub fn corners() -> [Point; 4] {
    let s3 = 3.0_f64.sqrt();
    [p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0), p(5.0, 5.0 * s3, 0.0), p(5.0, 5.0 * s3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt())]
}

fn mid(a: Point, b: Point) -> Point {
    a + (b - a) * 0.5
}

/// The lemon about the line `x``y`: the segment of the disc of radius 10 bulging 10 − 5√3 from
/// the chord XY, turned a whole turn about XY.
fn lemon(m: &mut Model, x: Point, y: Point, toward: Vector) -> Result<Shape, Refusal> {
    let along = (y - x).normalized();
    let out = (toward - along * toward.dot(along)).normalized();
    let crest = mid(x, y) + out * (10.0 - 5.0 * 3.0_f64.sqrt());
    let arc = Circle::arc_through(x, crest, y).map_err(|e| e.to_string())?;
    let arc = make::edge_from_curve(m, Curve::Trimmed(arc))?;
    let chord = segment(m, y, x)?;
    let section = flat(m, &[arc, chord])?;
    Ok(sweep::revolve(m, section, Axis::new(x, Direction::from_vector(along)), TAU)?.shape)
}

/// The half-space bounded by the plane through `a`, `b`, `c` on the side away from `w`.
fn away(m: &mut Model, a: Point, b: Point, c: Point, w: Point) -> kentron::Result<Shape> {
    let normal = Direction::from_vector((b - a).cross(c - a));
    let centre = a + ((b - a) + (c - a)) * (1.0 / 3.0);
    half_space(m, centre, normal, centre + (centre - w))
}

/// The Reuleaux tetrahedron with the edges `rounded` (pairs of corner indices) rounded.
pub fn meissner(m: &mut Model, rounded: &[(usize, usize)]) -> Result<Shape, Refusal> {
    let k = corners();
    let mut solid = Sphere::new(10.0).with_frame(Frame::from_z(k[0], Direction::Z)).build(m)?;
    for &c in &k[1..] {
        let ball = Sphere::new(10.0).with_frame(Frame::from_z(c, Direction::Z)).build(m)?;
        solid = boolean::intersection(m, solid, ball)?;
    }
    let centroid = Point::barycenter(&k.iter().map(|&c| (c, 1.0)).collect::<Vec<_>>());
    for &(i, j) in rounded {
        let others: Vec<usize> = (0..4).filter(|&n| n != i && n != j).collect();
        let (x, y, z, w) = (k[i], k[j], k[others[0]], k[others[1]]);
        let lemon = lemon(m, x, y, mid(x, y) - centroid)?;
        // the wedge about XY opposite ZW: beyond plane XYZ from W and beyond plane XYW from Z
        let beyond_z = away(m, x, y, z, w)?;
        let beyond_w = away(m, x, y, w, z)?;
        // what of the solid lies in the wedge and outside the lemon is cut away
        let near_z = boolean::intersection(m, solid, beyond_z)?;
        let in_wedge = boolean::intersection(m, near_z, beyond_w)?;
        let cut = boolean::difference(m, in_wedge, lemon)?;
        solid = boolean::difference(m, solid, cut)?;
    }
    Ok(solid)
}
